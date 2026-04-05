use std::collections::VecDeque;

struct Tarefa {
    codigo: u32,
    rotulo: String,
    restante: u32,
    fim: Option<u32>,
}

pub fn executar() {
    println!("=== Exercício 20: Escalonamento Round Robin ===\n");

    let fatia: u32 = 3;

    let dados_iniciais = vec![
        ("P1", 10),
        ("P2",  4),
        ("P3",  7),
        ("P4",  2),
        ("P5",  6),
    ];

    let mut fila_exec: VecDeque<Tarefa> = dados_iniciais
        .iter()
        .enumerate()
        .map(|(i, (nome, tempo))| Tarefa {
            codigo: (i + 1) as u32,
            rotulo: nome.to_string(),
            restante: *tempo,
            fim: None,
        })
        .collect();

    println!("  Quantum = {} | Lista inicial:", fatia);
    for (nome, tempo) in &dados_iniciais {
        println!("    {} → duração: {}", nome, tempo);
    }

    println!("\n  {:<6} {:<6} {:<12} {:<12}", "Tempo", "Proc", "Executado", "Restante");
    println!("  {}", "-".repeat(40));

    let mut tempo_total: u32 = 0;
    let mut finalizados: Vec<Tarefa> = Vec::new();

    while let Some(mut atual) = fila_exec.pop_front() {
        let usado = atual.restante.min(fatia);
        atual.restante -= usado;
        tempo_total += usado;

        println!(
            "  {:<6} {:<6} {:<12} {:<12}",
            tempo_total,
            atual.rotulo,
            usado,
            atual.restante
        );

        if atual.restante == 0 {
            atual.fim = Some(tempo_total);
            finalizados.push(atual);
        } else {
            fila_exec.push_back(atual);
        }
    }

    println!("\n  --- Resultado final ---");
    println!("  {:<6} {:<15}", "Proc", "Tempo final");
    println!("  {}", "-".repeat(25));

    finalizados.sort_by_key(|p| p.codigo);

    let mut soma = 0;
    for item in &finalizados {
        let t = item.fim.unwrap();
        soma += t;
        println!("  {:<6} {}", item.rotulo, t);
    }

    println!("  {}", "-".repeat(25));
    println!(
        "  Média: {:.1}\n",
        soma as f32 / finalizados.len() as f32
    );
}