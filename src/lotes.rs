use std::collections::VecDeque;

fn dividir_em_blocos(dados: &mut VecDeque<i32>, tam_bloco: usize) {
    let mut contador = 1;

    while !dados.is_empty() {
        let mut grupo: Vec<i32> = Vec::new();

        for _ in 0..tam_bloco {
            if let Some(valor) = dados.pop_front() {
                grupo.push(valor);
            } else {
                break;
            }
        }

        let total: i32 = grupo.iter().sum();

        println!(
            "  Bloco {:>2} | qtd: {:>2} | itens: {:>30?} | total: {}",
            contador,
            grupo.len(),
            grupo,
            total
        );

        contador += 1;
    }
}

pub fn executar() {
    println!("=== Exercício 19: Processamento em Blocos ===\n");

    let mut fila1: VecDeque<i32> = (1..=12).collect();
    println!("  Dados: {:?} | bloco = 4", Vec::from(fila1.clone()));
    dividir_em_blocos(&mut fila1, 4);

    println!();

    let mut fila2: VecDeque<i32> = (1..=10).collect();
    println!("  Dados: {:?} | bloco = 3", Vec::from(fila2.clone()));
    dividir_em_blocos(&mut fila2, 3);

    println!();
}