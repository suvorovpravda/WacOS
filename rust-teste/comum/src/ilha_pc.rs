//! Ordem das medições na Ilha. A prévia e o Shell usam as mesmas colunas.
pub const CHAVE: &str = "ilha_pc_cartoes";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cartao {
    Cpu,
    Memoria,
    Gpu,
    Rede,
}

use Cartao::*;
pub const TODOS: [Cartao; 4] = [Cpu, Memoria, Gpu, Rede];

impl Cartao {
    fn id(self) -> &'static str {
        match self {
            Cpu => "cpu",
            Memoria => "mem",
            Gpu => "gpu",
            Rede => "net",
        }
    }

    pub fn nome(self) -> &'static str {
        match self {
            Cpu => "CPU",
            Memoria => "Memória",
            Gpu => "GPU",
            Rede => "Rede",
        }
    }

    pub fn cor(self) -> u32 {
        match self {
            Cpu => 0x5aa9ff,
            Memoria => 0x4fd88a,
            Gpu => 0xb18cff,
            Rede => 0xffcf4a,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout(Vec<Cartao>);

impl Default for Layout {
    fn default() -> Self {
        Self(TODOS.to_vec())
    }
}

impl Layout {
    // Configuração ausente, inválida ou de uma versão desconhecida: não regrava nada.
    pub fn ler(valor: &str) -> Self {
        let mut ordem = Vec::new();
        for id in valor.split(',') {
            let Some(c) = TODOS.into_iter().find(|c| c.id() == id.trim()) else {
                return Self::default();
            };
            if ordem.contains(&c) {
                return Self::default();
            }
            ordem.push(c);
        }
        if ordem == [Gpu] { Self::default() } else { Self(ordem) }
    }

    pub fn valor(&self) -> String {
        self.0.iter().map(|c| c.id()).collect::<Vec<_>>().join(",")
    }

    // Índices do popup: 0 oculta, 1..=4 move ou reinsere nessa posição.
    pub fn posicao(&self, c: Cartao) -> usize {
        self.0.iter().position(|&x| x == c).map_or(0, |i| i + 1)
    }

    pub fn pode_ocultar(&self, c: Cartao) -> bool {
        self.0.iter().any(|&x| x != Gpu && x != c)
    }

    pub fn ultima_posicao(&self, c: Cartao) -> usize {
        self.0.len() + usize::from(!self.0.contains(&c))
    }

    pub fn mover(&mut self, c: Cartao, pos: usize) {
        if pos > self.ultima_posicao(c) || (pos == 0 && !self.pode_ocultar(c)) {
            return;
        }
        self.0.retain(|&x| x != c);
        if pos > 0 {
            self.0.insert(pos - 1, c);
        }
    }

    // Só os painéis médio e grande têm os dados da GPU. Sempre sobra um cartão.
    pub fn colunas(&self, painel: bool, l: f32, r: f32, gap: f32)
        -> impl Iterator<Item = (Cartao, f32, f32)> + '_
    {
        let visiveis = self.0.iter().copied().filter(move |&c| painel || c != Gpu);
        let n = visiveis.clone().count() as f32;
        let w = (r - l - (n - 1.0) * gap) / n;
        visiveis.enumerate().map(move |(i, c)| {
            let x = l + i as f32 * (w + gap);
            (c, x, x + w)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_and_invalid_values_use_the_original_order() {
        for value in ["", "gpu", "cpu,cpu", "mem,unknown", "net,", ",gpu", " , ", "0", "gpu,gpu,net"] {
            assert_eq!(Layout::ler(value).valor(), "cpu,mem,gpu,net", "{value}");
        }
        let default = Layout::default();
        let names = |panel| default.colunas(panel, 0., 430., 6.).map(|(c, _, _)| c.nome()).collect::<Vec<_>>();
        assert_eq!(names(false), ["CPU", "Memória", "Rede"]);
        assert_eq!(names(true), ["CPU", "Memória", "GPU", "Rede"]);
    }

    #[test]
    fn position_moves_without_swapping_or_losing_hidden_cards() {
        let mut draft = Layout::default();
        draft.mover(Rede, 1);
        draft.mover(Memoria, 0);
        assert_eq!(draft.valor(), "net,cpu,gpu");
        assert_eq!(draft.posicao(Memoria), 0);
        draft.mover(Cpu, 0);
        assert!(!draft.pode_ocultar(Rede));
        draft.mover(Rede, 0);
        draft.mover(Gpu, usize::MAX);
        assert_eq!(draft.valor(), "net,gpu");
        draft.mover(Memoria, 2);
        draft.mover(Rede, 3);
        assert_eq!(draft.valor(), "mem,gpu,net");
    }

    #[test]
    fn every_valid_order_fits_both_views_and_round_trips() {
        fn visit(cards: &mut Vec<Cartao>, checked: &mut usize) {
            if cards.iter().any(|&c| c != Gpu) {
                let layout = Layout(cards.clone());
                assert_eq!(Layout::ler(&layout.valor()), layout);
                *checked += 1;
                // Uma escolha nunca deixa a aba Sistema vazia nem reordena os outros cartões.
                for c in TODOS {
                    for pos in 0..=layout.ultima_posicao(c) {
                        let mut edit = layout.clone();
                        edit.mover(c, pos);
                        assert_eq!(Layout::ler(&edit.valor()), edit);
                        assert!(edit.colunas(false, 0., 300., 6.).next().is_some());
                        if pos == 0 && !layout.pode_ocultar(c) {
                            assert_eq!(edit, layout);
                        } else {
                            assert_eq!(edit.posicao(c), pos);
                            let others = |x: &Cartao| *x != c;
                            assert!(edit.0.iter().copied().filter(others).eq(cards.iter().copied().filter(others)));
                        }
                    }
                }
                for (panel, left, right, gap) in [(false, 10., 290., 6.), (false, 16., 420., 10.), (true, 14., 646., 8.)] {
                    let slots: Vec<_> = layout.colunas(panel, left, right, gap).collect();
                    let expected: Vec<_> = cards.iter().copied().filter(|&c| panel || c != Gpu).collect();
                    assert_eq!(slots.iter().map(|x| x.0).collect::<Vec<_>>(), expected);
                    assert_eq!(slots[0].1, left);
                    assert!((slots.last().unwrap().2 - right).abs() < 0.001);
                    assert!(slots.iter().all(|&(_, l, r)| r > l));
                    assert!(slots.windows(2).all(|p| (p[1].1 - p[0].2 - gap).abs() < 0.001));
                }
            }
            for c in TODOS {
                if !cards.contains(&c) {
                    cards.push(c);
                    visit(cards, checked);
                    cards.pop();
                }
            }
        }
        let mut count = 0;
        visit(&mut vec![], &mut count);
        assert_eq!(count, 63);
    }
}
