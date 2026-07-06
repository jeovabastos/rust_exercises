// Exercício 15 - Validação Preventiva de Strings Dinâmicas (Garantia de Escopo)

// O Conceito
// Imagine o seguinte cenário de terror no seu app: por algum bug no frontend, a variável folder chega na sua função Rust como uma string vazia ("").
// O código faria isso:
// - let search_term = format!("{}%", ""); // Resultado: "%"
// Passar apenas "%" para um DELETE FROM images WHERE path LIKE ? significa deletar absolutamente tudo o que estiver no banco de dados, pois o % sozinho casa com qualquer caminho!
// Para evitar que falhas no frontend destruam os dados do usuário, desenvolvedores seniores aplicam Cláusulas de Guarda (Guard Clauses). Nós checamos o estado da string antes de rodar a query e, se ela for perigosa ou inválida, paramos a execução imediatamente retornando um Err.

// Desafio Prático
// Criar uma função de validação que limpa os espaços em branco de um caminho de pasta e garante que ele seja seguro para gerar o termo de busca do SQLite.

fn delecao_segura(pasta: &str) -> Result<String, String> {
    let pasta_limpa = pasta.trim();

    if pasta_limpa.is_empty() {
        return Err("O caminho da pasta não pode ser vazio.".to_string());
    }

    Ok(format!("{}%", pasta_limpa))
}

fn main(){
    let termo_valido = delecao_segura("/home/user/images/mangas");
    println!("Caso 1: {:?}", termo_valido);

    let termo_invalido = delecao_segura("     ");
    println!("Caso 2: {:?}", termo_invalido);
}