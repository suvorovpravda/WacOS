// rustc --edition=2021 --test rust-teste/shell/tests/voz_stt.rs
// A entrada real usa áudio, reconhecimento e mensagens simulados. Sem DLL ou serviço.
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{mpsc, LazyLock, Mutex, MutexGuard};
use std::time::Duration;

#[derive(Default)]
struct Cenario {
    modo: &'static str,
    sem_modelo: bool,
    ocioso: bool,
    falha: bool,
    silencio: bool,
    sem_microfone: bool,
    mudou: bool,
    sem_chaves: bool,
    leituras: Vec<usize>,
    chamadas: Vec<&'static str>,
    mensagens: Vec<(Tipo, String)>,
    fim: Option<mpsc::Sender<()>>,
    salvo: Option<&'static str>,
}
static CASO: LazyLock<Mutex<Cenario>> = LazyLock::new(Default::default);
static SERIE: Mutex<()> = Mutex::new(());
fn caso() -> MutexGuard<'static, Cenario> { CASO.lock().unwrap() }
fn inicia(modo: &'static str) -> MutexGuard<'static, ()> {
    let trava = SERIE.lock().unwrap();
    *caso() = Cenario { modo, ..Default::default() };
    trava
}

pub struct HWND(isize);
#[derive(Debug, PartialEq)]
enum Tipo { Parcial, Final, Erro }
static ATIVA: AtomicBool = AtomicBool::new(false);
static PAL_ATIVA: AtomicBool = AtomicBool::new(false);
static GEN: AtomicI32 = AtomicI32::new(0);
static PAL_GEN: AtomicI32 = AtomicI32::new(0);
const COINIT_MULTITHREADED: u32 = 0;
#[allow(non_snake_case)]
unsafe fn CoInitializeEx(_: Option<()>, _: u32) {}
fn para_ditado() {}
fn retoma_palavra() { caso().fim.take().unwrap().send(()).unwrap(); }
fn manda(to: isize, msg: u32, _: i32, tipo: Tipo, texto: String) {
    assert_eq!((to, msg), (42, 17));
    caso().mensagens.push((tipo, texto));
}
fn tr(s: &str) -> String { s.into() }
macro_rules! log { ($($arg:tt)*) => { let _ = format!($($arg)*); } }
mod comum {
    pub mod whisper {
        pub const SOMENTE_LOCAL: &str = "whisper_local";
        pub fn modelo_padrao() -> &'static str { "base" }
        pub fn pronto(id: &str) -> bool {
            assert_eq!(id, "base");
            !crate::caso().sem_modelo
        }
    }
}
mod shell {
    pub fn setting(k: &str, padrao: &str) -> String {
        match k {
            "ilha_ia_ouvir" if !crate::caso().modo.is_empty() => crate::caso().modo.into(),
            "ilha_ia_ouvir" | "ilha_ia_nome" | "ilha_whisper_modelo" => padrao.into(),
            _ => panic!("ajuste inesperado: {k}"),
        }
    }
    pub fn read_settings() -> Option<&'static str> { crate::caso().salvo }
    pub fn apply_settings(s: &'static str) -> bool { crate::caso().modo = s; true }
    pub fn na_interface(f: Box<dyn FnOnce()>) { f() }
}
mod siri {
    pub fn le_chave(id: usize) -> String {
        let mut c = crate::caso();
        c.leituras.push(id);
        if c.sem_chaves { String::new() } else { "simulado".into() }
    }
}
mod ilha {
    pub fn ouvir_aviso(_: &str, _: &str, _: &str) { crate::caso().chamadas.push("aviso"); }
}
fn agora() -> u64 { 0 }
fn acha_nome(_: &str, _: &str) -> Option<String> { None }
fn whisper_ocioso() -> bool { caso().ocioso }
fn whisper_prepara(_: &[Fonte]) { caso().chamadas.push("prepara"); }
fn grava(_: i32) -> Result<Vec<u8>, ()> {
    let mut c = caso();
    c.chamadas.push("grava");
    if c.sem_microfone { return Err(()); }
    if c.silencio { return Ok(Vec::new()); }
    Ok(vec![0, 0])
}
fn ouvir_windows(_: isize, _: u32, _: i32) { caso().chamadas.push("windows"); }
fn transcreve_whisper(wav: &[u8]) -> Result<String, String> {
    assert_eq!(&wav[..4], b"RIFF");
    assert_eq!(&wav[44..], &[0, 0]);
    let mut c = caso();
    c.chamadas.push("whisper");
    if c.mudou { c.modo = "whisper_local"; }
    if c.falha { Err("detalhe privado".into()) } else { Ok("texto".into()) }
}
fn transcreve_groq(_: &[u8]) -> Result<String, String> {
    caso().chamadas.push("groq");
    Ok("nuvem".into())
}
fn transcreve(_: &[u8], id: usize) -> Result<String, String> {
    caso().chamadas.push(match id { 1 => "gemini", 3 => "openai", _ => panic!() });
    Ok("nuvem".into())
}

include!("../src/voz_stt.rs");

fn ditado() -> MutexGuard<'static, Cenario> {
    let (tx, rx) = mpsc::channel();
    caso().fim = Some(tx);
    ouvir(HWND(42), 17);
    rx.recv_timeout(Duration::from_secs(3)).unwrap();
    assert!(!ATIVA.load(Ordering::SeqCst));
    caso()
}

#[test]
fn local_sem_motor_ou_modelo_recusa_antes_do_microfone() {
    let _trava = inicia("whisper_local");
    caso().sem_modelo = true;
    let c = ditado();
    assert!(c.chamadas.is_empty());
    assert!(c.leituras.is_empty());
    assert_eq!(c.mensagens, [(Tipo::Erro, "Transcrição local indisponível. Verifique o motor e o modelo do Whisper nos Ajustes.".into())]);
}
#[test]
fn local_funciona_sem_consultar_chaves() {
    let _trava = inicia("whisper_local");
    let c = ditado();
    assert_eq!(c.chamadas, ["prepara", "grava", "whisper"]);
    assert!(c.leituras.is_empty());
    assert_eq!(c.mensagens, [(Tipo::Parcial, "Entendendo…".into()), (Tipo::Final, "texto".into())]);
}
#[test]
fn local_falhou_sem_reserva_nem_detalhes_privados() {
    let _trava = inicia("whisper_local");
    caso().falha = true;
    let c = ditado();
    assert_eq!(c.chamadas, ["prepara", "grava", "whisper"]);
    assert!(c.leituras.is_empty());
    assert_eq!(c.mensagens.last(), Some(&(Tipo::Erro, "O Whisper local não conseguiu transcrever. Nenhum outro serviço foi usado.".into())));
}
#[test]
fn whisper_e_automatico_preservam_groq_e_aviso() {
    for modo in ["whisper", "auto", "", "desconhecido"] {
        let _trava = inicia(modo);
        caso().falha = true;
        let c = ditado();
        assert_eq!(c.chamadas, ["prepara", "grava", "whisper", "groq", "aviso"]);
        assert_eq!(c.mensagens.last(), Some(&(Tipo::Final, "nuvem".into())));
    }
}
#[test]
fn sem_whisper_preserva_groq_ou_windows() {
    for sem_chaves in [false, true] {
        let _trava = inicia("whisper");
        caso().sem_modelo = true;
        caso().sem_chaves = sem_chaves;
        let c = ditado();
        if sem_chaves { assert_eq!(c.chamadas, ["windows"]); }
        else { assert_eq!(c.chamadas, ["prepara", "grava", "groq"]); }
    }
}
#[test]
fn escolhas_explicitas_continuam_primeiro() {
    for modo in ["groq", "gemini", "openai", "windows"] {
        let _trava = inicia(modo);
        let c = ditado();
        assert_eq!(c.chamadas.last(), Some(&modo));
        assert_eq!(c.chamadas.len(), if modo == "windows" { 1 } else { 3 });
    }
}
#[test]
fn ativa_local_enquanto_whisper_falha_bloqueia_reserva() {
    let _trava = inicia("auto");
    caso().falha = true;
    caso().mudou = true;
    let c = ditado();
    assert_eq!(c.chamadas, ["prepara", "grava", "whisper"]);
    assert_eq!(c.mensagens.last().unwrap().0, Tipo::Erro);
}
#[test]
fn interrupcao_nao_amplia_permissao_durante_a_fala() {
    let _trava = inicia("whisper_local");
    let cad = cadeia();
    caso().modo = "openai";
    caso().falha = true;
    assert!(transcreve_cadeia(&[0, 0], &cad).is_err());
    assert_eq!(caso().chamadas, ["whisper"]);
    let antes = cadeia();
    caso().modo = "whisper_local";
    assert!(transcreve_cadeia(&[0, 0], &antes).is_err());
    assert_eq!(caso().chamadas, ["whisper"]);
}
#[test]
fn nome_so_local_pausa_se_ocioso_ou_ausente() {
    let _trava = inicia("whisper_local");
    assert_eq!(rota_nome(), EscutaNome::Whisper);
    caso().ocioso = true;
    assert_eq!(rota_nome(), EscutaNome::Pausa);
    caso().ocioso = false;
    caso().sem_modelo = true;
    assert_eq!(rota_nome(), EscutaNome::Pausa);
    caso().modo = "auto";
    assert_eq!(rota_nome(), EscutaNome::Windows);
    assert!(caso().leituras.is_empty());
}
#[test]
fn teste_ouvir_carrega_opcao_e_recusa_sem_modelo() {
    let _trava = inicia("");
    let dir = std::env::temp_dir().join(format!("voz-stt-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let wav = dir.join("teste.wav");
    let nome = wav.to_str().unwrap();
    std::fs::write(&wav, wav_de(&[0, 0])).unwrap();
    assert_eq!(teste_ouvir(nome), 3);
    caso().salvo = Some("whisper_local");
    caso().sem_modelo = true;
    assert_eq!(teste_ouvir(nome), 4);
    let txt = dir.join("teste.wav.txt");
    let saida = std::fs::read_to_string(&txt).unwrap();
    assert!(saida.contains("ERRO|0|Transcrição local indisponível"));
    assert!(caso().chamadas.is_empty());
    caso().sem_modelo = false;
    assert_eq!(teste_ouvir(nome), 0);
    assert_eq!(caso().chamadas, ["whisper", "whisper"]);
    assert!(caso().leituras.is_empty());
    caso().salvo = Some("whisper");
    caso().falha = true;
    assert_eq!(teste_ouvir(nome), 0);
    let saida = std::fs::read_to_string(&txt).unwrap();
    assert_eq!(saida.lines().filter(|linha| linha.starts_with("Groq|0|nuvem|")).count(), 2);
    std::fs::remove_file(txt).unwrap();
    std::fs::remove_file(wav).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn silencio_e_erro_de_captura_nao_transcrevem() {
    for silencio in [true, false] {
        let _trava = inicia("whisper_local");
        caso().silencio = silencio;
        caso().sem_microfone = !silencio;
        let c = ditado();
        assert_eq!(c.chamadas, ["prepara", "grava"]);
        assert!(c.leituras.is_empty());
        assert_eq!(c.mensagens.len(), 1);
        assert_eq!(c.mensagens[0].0, if silencio { Tipo::Final } else { Tipo::Erro });
        assert_eq!(c.mensagens[0].1.is_empty(), silencio);
    }
}
#[test]
fn ordem_das_reservas_existentes_nao_muda() {
    use Fonte::*;
    for (modo, ordem) in [
        ("auto", vec![Whisper, Groq]),
        ("whisper", vec![Whisper, Groq]),
        ("groq", vec![Groq, Whisper]),
        ("openai", vec![OpenAI, Whisper, Groq]),
        ("gemini", vec![Gemini, Whisper, Groq]),
    ] {
        let _trava = inicia(modo);
        assert_eq!(cadeia().fontes(), ordem);
    }
}
