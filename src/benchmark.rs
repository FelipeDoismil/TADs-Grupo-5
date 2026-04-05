use std::collections::VecDeque;
use std::time::Instant;

const TOTAL: usize = 10_000;

struct FilaSimples {
    lista: Vec<i32>,
}

impl FilaSimples {
    fn novo() -> Self {
        FilaSimples { lista: Vec::new() }
    }

    fn adicionar(&mut self, valor: i32) {
        self.lista.push(valor);
    }

    fn remover(&mut self) -> Option<i32> {
        if self.lista.is_empty() {
            None
        } else {
            Some(self.lista.remove(0))
        }
    }
}

struct FilaLoop {
    dados: Vec<Option<i32>>,
    limite: usize,
    inicio: usize,
    fim: usize,
    qtd: usize,
}

impl FilaLoop {
    fn novo(limite: usize) -> Self {
        FilaLoop {
            dados: vec![None; limite],
            limite,
            inicio: 0,
            fim: 0,
            qtd: 0,
        }
    }

    fn adicionar(&mut self, valor: i32) -> bool {
        if self.qtd == self.limite {
            return false;
        }

        self.dados[self.fim] = Some(valor);
        self.fim = (self.fim + 1) % self.limite;
        self.qtd += 1;
        true
    }

    fn remover(&mut self) -> Option<i32> {
        if self.qtd == 0 {
            return None;
        }

        let valor = self.dados[self.inicio].take();
        self.inicio = (self.inicio + 1) % self.limite;
        self.qtd -= 1;

        valor
    }
}

pub fn executar() {
    println!("=== Exercício 17: Teste de Desempenho ({} itens) ===\n", TOTAL);

    let mut fila1 = FilaSimples::novo();
    let inicio = Instant::now();
    for i in 0..TOTAL {
        fila1.adicionar(i as i32);
    }
    for _ in 0..TOTAL {
        fila1.remover();
    }
    let tempo1 = inicio.elapsed();

    let mut fila2: VecDeque<i32> = VecDeque::new();
    let inicio = Instant::now();
    for i in 0..TOTAL {
        fila2.push_back(i as i32);
    }
    for _ in 0..TOTAL {
        fila2.pop_front();
    }
    let tempo2 = inicio.elapsed();

    let mut fila3 = FilaLoop::novo(TOTAL);
    let inicio = Instant::now();
    for i in 0..TOTAL {
        fila3.adicionar(i as i32);
    }
    for _ in 0..TOTAL {
        fila3.remover();
    }
    let tempo3 = inicio.elapsed();

    println!("  {:<20} {:>15}", "Tipo", "Tempo");
    println!("  {}", "-".repeat(37));
    println!("  {:<20} {:>15?}", "Vec simples", tempo1);
    println!("  {:<20} {:>15?}", "VecDeque", tempo2);
    println!("  {:<20} {:>15?}", "Fila circular", tempo3);

    println!("\nResumo:");
    println!("  - Vec simples é mais lento por causa do remove(0).");
    println!("  - VecDeque e fila circular são mais eficientes (O(1)).\n");
}