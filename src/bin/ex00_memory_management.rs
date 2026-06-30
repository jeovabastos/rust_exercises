// Exercício 00 - Gerenciamento de memoria com std::mem::take

// O Conceito
// Em Rust, você não pode simplesmente mover dados de dentro de uma referência mutável (&mut) porque isso deixaria a variável original em um estado inválido (um "buraco" na memória). O std::mem::take resolve isso deixando um valor padrão do tipo (no caso de um Vec, um vetor vazio []) no lugar e te dando o controle do conteúdo antigo.

// Desafio Prático
// O código abaixo cria uma função que processa um "lote" de strings de um buffer mutável, extraindo as strings atuais para processá-las e deixar o buffer original vazio e pronto para a próxima rodada, sem recriar o vetor.

use std::mem;

fn processar_e_limpar(buffer: &mut Vec<String>) -> Vec<String>{
    // usa o mem::take para tirar o Vec antigo e deixar um Vec::new() no lugar
    let dados_extraidos = mem::take(buffer);

    // converte para caixa alta e retorna o novo valor
    dados_extraidos
        .into_iter()
        .map(|s| s.to_uppercase())
        .collect()
}

fn main() {
    let mut meu_buffer = vec!["rust".to_string(), "tauri".to_string()];
    let processadas = processar_e_limpar(&mut meu_buffer);
    println!("Processadas: {:?}", processadas);
}

// Explicação "arrumadinha" usando AI:

// Se você tentasse fazer apenas let dados = *buffer;, o compilador de Rust impediria o código de rodar com um erro de move out of mutable reference. O Rust não permite que você deixe uma referência mutável apontando para um "buraco vazio" na memória.
// O std::mem::take faz uma dança segura na memória:
// Ele lê o tipo que está ali dentro (no caso, Vec<String>).
// Ele vê qual é o valor padrão (Default) desse tipo. Para vetores, o padrão é um vetor vazio sem alocação de heap (Vec::new()).
// Ele troca instantaneamente o vetor cheio pelo vetor vazio dentro do seu meu_buffer.
// Ele te entrega o vetor cheio original com a posse total (ownership) dele, permitindo que você use .into_iter() para consumir as strings e transformá-las.