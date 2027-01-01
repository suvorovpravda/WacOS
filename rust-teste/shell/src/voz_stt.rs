// Entrada de voz da Siri, Spotlight e Ilha. Incluído em voz.rs e no teste sem Windows.
// Só a transcrição (STT) passa por aqui. A voz de saída e o serviço de IA têm ajustes próprios.
pub const CHAVE_GROQ: usize = 101;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Fonte {
    Whisper,
    Groq,
    OpenAI,
    Gemini,
}
impl Fonte {
    fn nome(self) -> &'static str {
        match self {
            Fonte::Whisper => "Whisper (no PC)",
            Fonte::Groq => "Groq",
            Fonte::OpenAI => "OpenAI",
            Fonte::Gemini => "Gemini",
        }
    }
}
fn whisper_modelo() -> String {
    shell::setting("ilha_whisper_modelo", comum::whisper::modelo_padrao())
}
fn disponivel(f: Fonte) -> bool {
    match f {
        Fonte::Whisper => comum::whisper::pronto(&whisper_modelo()),
        Fonte::Groq => !siri::le_chave(CHAVE_GROQ).is_empty(),
        Fonte::OpenAI => !siri::le_chave(3).is_empty(),
        Fonte::Gemini => !siri::le_chave(1).is_empty(),
    }
}
// Uma recusa nunca é uma lista vazia: esta costumava acionar o reconhecimento online do Windows.
#[derive(Debug, PartialEq)]
enum Rota {
    Windows,
    Local,
    Indisponivel,
    Cadeia(Vec<Fonte>),
}
impl Rota {
    fn fontes(&self) -> &[Fonte] {
        match self {
            Self::Local => &[Fonte::Whisper],
            Self::Cadeia(v) => v,
            Self::Windows | Self::Indisponivel => &[],
        }
    }
}

fn somente_local() -> bool {
    shell::setting("ilha_ia_ouvir", "auto") == comum::whisper::SOMENTE_LOCAL
}

fn erro_local() -> String {
    tr("Transcrição local indisponível. Verifique o motor e o modelo do Whisper nos Ajustes.")
}

fn erro_mudanca() -> String {
    tr("A opção de transcrição mudou. Fale de novo.")
}

fn rota_local() -> Rota {
    if disponivel(Fonte::Whisper) { Rota::Local } else { Rota::Indisponivel }
}

fn cadeia() -> Rota {
    let esc = shell::setting("ilha_ia_ouvir", "auto");
    let primeira = match esc.as_str() {
        comum::whisper::SOMENTE_LOCAL => return rota_local(),
        "windows" => return Rota::Windows,
        "whisper" => Some(Fonte::Whisper),
        "groq" => Some(Fonte::Groq),
        "openai" => Some(Fonte::OpenAI),
        "gemini" => Some(Fonte::Gemini),
        _ => None,
    };
    let mut v: Vec<Fonte> = primeira.into_iter().collect();
    for f in [Fonte::Whisper, Fonte::Groq] {
        if !v.contains(&f) {
            v.push(f);
        }
    }
    v.retain(|f| disponivel(*f));
    if v.is_empty() { Rota::Windows } else { Rota::Cadeia(v) }
}

#[derive(Debug, PartialEq)]
enum EscutaNome {
    Whisper,
    Windows,
    Pausa,
}

fn rota_nome() -> EscutaNome {
    let esc = shell::setting("ilha_ia_ouvir", "auto");
    if esc != "windows" && disponivel(Fonte::Whisper) && !whisper_ocioso() {
        EscutaNome::Whisper
    } else if esc == comum::whisper::SOMENTE_LOCAL {
        EscutaNome::Pausa
    } else {
        EscutaNome::Windows
    }
}

fn wav_de(pcm: &[u8]) -> Vec<u8> {
    let mut wav: Vec<u8> = Vec::with_capacity(pcm.len() + 44);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + pcm.len() as u32).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&16000u32.to_le_bytes());
    wav.extend_from_slice(&32000u32.to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&(pcm.len() as u32).to_le_bytes());
    wav.extend_from_slice(pcm);
    wav
}

/// o PCM e a taxa de um WAV
fn wav_pcm(b: &[u8]) -> Option<(&[u8], u32)> {
    let f = b.windows(4).position(|w| w == b"fmt ")?;
    let taxa = u32::from_le_bytes(b.get(f + 12..f + 16)?.try_into().ok()?);
    let d = b.windows(4).position(|w| w == b"data")?;
    Some((b.get(d + 8..)?, taxa.clamp(8000, 48000)))
}

/// Começa a ouvir e devolve o texto ou o erro pela mensagem da janela que pediu.
pub fn ouvir(to: HWND, msg: u32) {
    para_ditado();
    let gen = GEN.fetch_add(1, Ordering::SeqCst) + 1;
    ATIVA.store(true, Ordering::SeqCst);
    PAL_GEN.fetch_add(1, Ordering::SeqCst); // a palavra de ativação larga o microfone antes; volta no fim
    // Uma gravação iniciada no modo só local nunca ganha permissão de sair do PC.
    let local = somente_local();
    let to = to.0 as isize;
    std::thread::spawn(move || {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        }
        for _ in 0..40 {
            if !PAL_ATIVA.load(Ordering::SeqCst) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50)); // até 2 s para a escuta da palavra fechar
        }
        if gen != GEN.load(Ordering::SeqCst) {
            return;
        }
        let cad = if local { rota_local() } else { cadeia() };
        match cad {
            Rota::Indisponivel => manda(to, msg, gen, Tipo::Erro, erro_local()),
            Rota::Windows => ouvir_windows(to, msg, gen),
            Rota::Local | Rota::Cadeia(_) => {
                whisper_prepara(cad.fontes());
                log!("voz: ouvindo (gravação; transcrição: {})", cad.fontes().iter().map(|f| f.nome()).collect::<Vec<_>>().join(" -> "));
                match grava(gen) {
                    Err(()) => manda(to, msg, gen, Tipo::Erro, tr("Não deu para ouvir agora. Confira se há um microfone ligado.")),
                    Ok(pcm) if pcm.is_empty() => manda(to, msg, gen, Tipo::Final, String::new()),
                    Ok(pcm) => {
                        manda(to, msg, gen, Tipo::Parcial, tr("Entendendo…"));
                        match transcreve_cadeia(&pcm, &cad) {
                            Ok((_, t)) => manda(to, msg, gen, Tipo::Final, t),
                            Err(e) => manda(to, msg, gen, Tipo::Erro, e),
                        }
                    }
                }
            }
        }
        if gen == GEN.load(Ordering::SeqCst) {
            ATIVA.store(false, Ordering::SeqCst);
            retoma_palavra();
        }
    });
}

/// o teste sem microfone: --teste-ouvir=<arquivo.wav> (16 kHz mono 16 bits) passa pela cadeia como uma fala de verdade e
/// grava "<fonte>|<ms>|<texto>" (ou "ERRO|...") em <arquivo.wav>.txt; transcreve duas vezes para medir com o modelo quente
/// Códigos: 2 WAV inválido, 3 ajustes indisponíveis, 4 recusa no modo só local, 5 erro de gravação.
pub fn teste_ouvir(caminho: &str) -> i32 {
    let b = std::fs::read(caminho).unwrap_or_default();
    let Some((pcm, _)) = wav_pcm(&b) else { return 2 };
    // Este comando é executado antes da inicialização normal do Shell.
    if !shell::read_settings().is_some_and(shell::apply_settings) {
        return 3;
    }
    let cad = cadeia();
    let mut codigo = 0;
    let mut saida = format!("cadeia: {}\n", cad.fontes().iter().map(|f| f.nome()).collect::<Vec<_>>().join(" -> "));
    for _ in 0..2 {
        let t0 = agora();
        match transcreve_cadeia(pcm, &cad) {
            Ok((fonte, t)) => saida += &format!("{}|{}|{t}|nome: {:?}\n", fonte.nome(), agora() - t0, acha_nome(&t, &shell::setting("ilha_ia_nome", "Jarvis"))),
            Err(e) => {
                saida += &format!("ERRO|{}|{e}\n", agora() - t0);
                if matches!(cad, Rota::Indisponivel | Rota::Local) {
                    codigo = 4;
                    break;
                }
            }
        }
    }
    if std::fs::write(format!("{caminho}.txt"), saida).is_err() { return 5; }
    codigo
}
/// transcreve pela cadeia; Ok((fonte, texto)) ou Err(mensagem para a pessoa). Cada troca vai para o log e para o aviso da Ilha
fn transcreve_cadeia(pcm: &[u8], rota: &Rota) -> std::result::Result<(Fonte, String), String> {
    let cad = match rota {
        Rota::Indisponivel => return Err(erro_local()),
        Rota::Local => return transcreve_whisper(&wav_de(pcm))
            .map(|t| (Fonte::Whisper, t))
            .map_err(|_| tr("O Whisper local não conseguiu transcrever. Nenhum outro serviço foi usado.")),
        Rota::Cadeia(v) => v.as_slice(),
        Rota::Windows => &[][..], // o teste WAV não usa o microfone do Windows
    };
    let wav = wav_de(pcm);
    let mut ultimo = String::new();
    for (i, f) in cad.iter().enumerate() {
        // A opção pode mudar durante a gravação, a interrupção ou uma tentativa do Whisper.
        if *f != Fonte::Whisper && somente_local() {
            return Err(erro_mudanca());
        }
        let r = match f {
            Fonte::Whisper => transcreve_whisper(&wav),
            Fonte::Groq => transcreve_groq(&wav),
            Fonte::OpenAI => transcreve(pcm, 3),
            Fonte::Gemini => transcreve(pcm, 1),
        };
        match r {
            Ok(t) => {
                if i > 0 {
                    let (de, para) = (cad[0].nome(), f.nome());
                    let motivo = ultimo.clone();
                    shell::na_interface(Box::new(move || crate::ilha::ouvir_aviso(de, para, &motivo)));
                }
                return Ok((*f, t));
            }
            Err(e) => {
                log!("voz: transcrição no {} falhou ({e}); {}", f.nome(), cad.get(i + 1).map(|p| format!("tenta o {}", p.nome())).unwrap_or_else(|| "nenhum outro".into()));
                ultimo = e;
            }
        }
    }
    Err(format!("{} {}", tr("O serviço não transcreveu o áudio:"), ultimo.chars().take(120).collect::<String>()))
}
