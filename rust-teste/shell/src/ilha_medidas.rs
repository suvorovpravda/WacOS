//! Medições da Ilha: a ausência de uma amostra interrompe a curva, sem inventar um zero.
use std::collections::{HashMap, VecDeque};

#[derive(Default)]
pub struct Stats {
    pub cpu: VecDeque<f32>,
    pub mem: VecDeque<f32>,
    pub net: VecDeque<f32>,
    pub rede: Option<(f64, f64)>,
    tempos: Option<(u64, u64, u64)>,
    interfaces: HashMap<u32, (u32, u32)>,
    instante: f64,
}

pub fn amostra(hist: &mut VecDeque<f32>, valor: Option<f32>) {
    if let Some(v) = valor {
        hist.push_back(v);
        while hist.len() > 40 {
            hist.pop_front();
        }
    } else {
        hist.clear();
    }
}

impl Stats {
    pub fn processador(&mut self, tempos: Option<(u64, u64, u64)>) {
        let uso = self.tempos.zip(tempos).and_then(|((i0, k0, u0), (i, k, u))| {
            let di = i.checked_sub(i0)?;
            let dt = k.checked_sub(k0)?.checked_add(u.checked_sub(u0)?)?;
            (dt > 0 && di <= dt).then(|| (dt - di) as f32 / dt as f32)
        });
        self.tempos = tempos;
        amostra(&mut self.cpu, uso);
    }

    pub fn memoria(&mut self, carga: Option<u32>) {
        amostra(&mut self.mem, carga.filter(|&x| x <= 100).map(|x| x as f32 / 100.0));
    }

    pub fn trafego(&mut self, agora: f64, atuais: HashMap<u32, (u32, u32)>) {
        let segundos = (agora - self.instante) / 1000.0;
        // GetIfTable usa contadores de 32 bits. Só compara interfaces presentes nas duas leituras.
        self.rede = atuais.iter().filter_map(|(id, &(i, o))| {
            let &(i0, o0) = self.interfaces.get(id)?;
            Some((i.wrapping_sub(i0) as f64, o.wrapping_sub(o0) as f64))
        }).reduce(|(a, b), (i, o)| (a + i, b + o))
          .filter(|_| segundos > 0.0)
          .map(|(i, o)| (i / segundos, o / segundos));
        self.instante = agora;
        self.interfaces = atuais;
        amostra(&mut self.net, self.rede.map(|(i, o)| (i + o) as f32));
    }
}

pub fn percentual(amostras: &VecDeque<f32>) -> String {
    amostras.back().map_or_else(|| "—".into(), |v| format!("{}%", (v * 100.0).round()))
}

pub fn rate(bps: Option<f64>) -> String {
    match bps {
        Some(v) if v >= 1e6 => format!("{:.1} MB/s", v / 1e6),
        Some(v) => format!("{:.0} KB/s", v / 1e3),
        None => "—".into(),
    }
}

pub fn gpu_pdh(valores: &[(String, f64)]) -> Option<f32> {
    let soma = valores.iter().map(|x| x.1).filter(|v| v.is_finite() && *v >= 0.0).reduce(|a, b| a + b)?;
    Some((soma as f32 / 100.0).min(1.0))
}

pub fn disco_pdh(valores: &[(String, f64)], raiz: &str) -> Option<f64> {
    valores.iter().find(|x| x.0.eq_ignore_ascii_case(raiz)).map(|x| x.1)
        .filter(|v| v.is_finite() && *v >= 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpu_baseline_zero_failure_and_counter_reset() {
        let mut stats = Stats::default();
        for (sample, expected) in [
            (Some((5, 6, 2)), "—"),
            (Some((6, 7, 2)), "0%"),
            (Some((7, 8, 3)), "50%"),
            (Some((7, 8, 3)), "—"),
            (Some((0, 0, 0)), "—"),
            (None, "—"),
            (Some((20, 33, 99)), "—"),
            (Some((20, 34, 99)), "100%"),
        ] {
            stats.processador(sample);
            assert_eq!(percentual(&stats.cpu), expected);
        }
        assert_eq!(stats.cpu.len(), 1);
    }

    #[test]
    fn memory_and_history_have_no_synthetic_zero() {
        let mut stats = Stats::default();
        for i in 0..50 {
            stats.memoria(Some(i));
        }
        assert_eq!(stats.mem.len(), 40);
        assert_eq!(percentual(&stats.mem), "49%");
        stats.memoria(None);
        assert!(stats.mem.is_empty());
        stats.memoria(Some(0));
        assert_eq!(percentual(&stats.mem), "0%");
        stats.memoria(Some(101));
        assert_eq!(percentual(&stats.mem), "—");
    }

    #[test]
    fn network_pairs_consecutive_samples_only_and_handles_wrap() {
        let mut s = Stats::default();
        let data = |id, x| HashMap::from([(id, (x, 0))]);
        s.trafego(0., data(1, u32::MAX));
        assert_eq!(s.rede, None);
        s.trafego(1000., data(1, 999));
        assert_eq!(s.rede, Some((1000., 0.)));
        s.trafego(2000., data(1, 999));
        assert_eq!(s.rede, Some((0., 0.)));
        s.trafego(3000., data(2, 33));
        assert!(s.net.is_empty());
        s.trafego(4000., HashMap::new());
        s.trafego(5000., data(1, 999));
        assert_eq!(s.rede, None);
        s.trafego(5000., data(1, 1000));
        assert_eq!(s.rede, None);
    }

    #[test]
    fn absent_gpu_and_disk_counters_are_distinct_from_idle() {
        assert_eq!(gpu_pdh(&[]), None);
        assert_eq!(gpu_pdh(&[("a".into(), f64::NAN), ("b".into(), -1.)]), None);
        assert_eq!(gpu_pdh(&[("a".into(), 0.)]), Some(0.));
        assert_eq!(gpu_pdh(&[("a".into(), 40.), ("b".into(), 70.)]), Some(1.));
        let counters = [("C:".into(), 0.), ("D:".into(), f64::INFINITY)];
        assert_eq!(rate(disco_pdh(&counters, "c:")), "0 KB/s");
        assert_eq!(rate(disco_pdh(&counters, "D:")), "—");
        assert_eq!(rate(disco_pdh(&counters, "E:")), "—");
        assert_eq!(rate(disco_pdh(&[], "C:")), "—");
        assert_eq!(rate(Some(1.2e6)), "1.2 MB/s");
    }
}
