// Exercício 14 - O Unit Type () e Funções de Efeito Colateral
// O Conceito
// Em muitas linguagens de programação, quando uma função não retorna nenhum valor, ela é marcada como void. Em Rust, no entanto, todas as funções precisam retornar algo, porque o Rust é baseado em expressões.
// Quando uma função serve apenas para gerar um efeito colateral — ou seja, ela faz uma ação (como deletar coisas no banco de dados) mas não tem nenhum dado útil para devolver no final —, ela retorna o tipo unitário, escrito como ().
// O tipo () é uma tupla vazia. Ele ocupa exatamente 0 bytes na memória. Quando você escreve Result<(), String>, você está dizendo para o compilador:
// "Se der errado, eu te volto uma String explicando o erro."
// "Se der certo, eu te volto um sinal de sucesso, mas sem nenhum dado extra dentro dele."

// Desafio Prático
// Vamos criar uma função que limpa uma fila de mensagens simulada. Se a fila for limpa com sucesso, ela retorna Ok(()).

fn limpar_fila_mensagens(quantidade: u32) -> Result<(), String> {
    if quantidade > 100 {
        return Err("Fila muito grande para limpar de uma vez".to_string());
    }

    println!("Limpando mensagens da memória: {}", quantidade);

    Ok(())
}

fn main(){
    let _resultado_sucesso = limpar_fila_mensagens(25);
    println!("Caso 1 retornou OK(()) como esperado");
    
    let resultado_erro = limpar_fila_mensagens(252);
    println!("Caso 2 retornou erro como esperado: {:?}", resultado_erro);
    
    // {} chama a trait Display: Feito para o usuário final. Mostra o texto de um jeito limpo e amigável.
    // {:?} chama a trait Debug: Feito para o desenvolvedor. Mostra a estrutura interna exata do dado, incluindo o nome de Enums, caminhos de arquivo, aspas e detalhes técnicos.
    // Se você tentar usar {}  em um Result, em um Option, em um Vec ou em uma Struct sua, o compilador vai travar com um erro gigante dizendo que aquele tipo não implementa std::fmt::Display.
}