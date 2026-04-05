pub fn executar() {
    println!("=== Exercício 18: Escolha de TAD ===\n");

    let lista_casos = vec![
        (
            "(a) Função desfazer (Ctrl+Z)",
            "Pilha",
            "Funciona no estilo LIFO: a última ação realizada é a primeira a ser desfeita.",
        ),
        (
            "(b) Pedidos de restaurante",
            "Fila",
            "Os pedidos seguem a ordem de chegada (FIFO), garantindo justiça no atendimento.",
        ),
        (
            "(c) Verificação de tags HTML",
            "Pilha",
            "Cada tag aberta é empilhada e removida ao fechar, garantindo correspondência correta.",
        ),
        (
            "(d) Percorrer diretórios em largura",
            "Fila",
            "A busca em largura visita elementos por níveis, usando uma fila para controle.",
        ),
        (
            "(e) Verificar palíndromo",
            "Deque",
            "Permite comparar início e fim facilmente removendo elementos dos dois lados.",
        ),
    ];

    for caso in lista_casos {
        let (descricao, estrutura, motivo) = caso;

        println!("  Situação : {}", descricao);
        println!("  Estrutura: {}", estrutura);
        println!("  Motivo   : {}", motivo);
        println!();
    }
}
