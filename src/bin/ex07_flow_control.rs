// Exercício 07 - Controle de Fluxo Exaustivo com match

// O Conceito
// Diferente do switch de outras linguagens, o match no Rust:
// Ele é uma expressão: Isso significa que ele avalia as condições e retorna um valor que pode ser atribuído diretamente a uma variável (exatamente como você fez com let rows = match ...).
// Ele é exaustivo: Se você esquecer de tratar o caso None (ou qualquer possibilidade do seu dado), o compilador do Rust se recusa a rodar o programa. Isso elimina bugs de caminhos de código esquecidos.

// Desafio Prático
// Simular o sistema de filtros de busca da sua galeria de imagens. O usuário pode filtrar por imagens favoritadas, por uma busca de texto específica, ou ver tudo sem filtro nenhum.

enum FiltroBusca {
    Todos,
    ApenasFavoritos,
    PorTexto(String),
}

fn gerar_clausula_sql(filtro: FiltroBusca) -> String {
    match filtro {
        FiltroBusca::Todos => "WHERE 1=1".to_string(),
        FiltroBusca::ApenasFavoritos => "WHERE favoritado = 1".to_string(),
        FiltroBusca::PorTexto(termo) => format!("WHERE nome LIKE '%{}%'", termo),
    }
}

fn main(){
    let sql_todos = gerar_clausula_sql(FiltroBusca::Todos);
    println!("SQL Caso 1: {}", sql_todos);

    let sql_favs = gerar_clausula_sql(FiltroBusca::ApenasFavoritos);
    println!("SQL Caso 2: {}", sql_favs);

    let sql_busca = gerar_clausula_sql(FiltroBusca::PorTexto("natureza".to_string()));
    println!("SQL Caso 3: {}", sql_busca);
}