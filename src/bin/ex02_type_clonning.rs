// Exercício 02: Clonagem de Tipos com Contagem de Referências (Arc / Pool de Conexões)

// O Conceito
// Quando clonamos um SqlitePool, não estamos copiando o banco de dados inteiro na memória, mas sim duplicando um ponteiro inteligente que aponta para o mesmo pool de conexões. Isso permite que várias threads ou tarefas assíncronas usem o banco simultaneamente.

// Desafio Prático
// Simular a lógica onde múltiplas tarefas precisam de acesso ao banco de dados.

use std::sync::Arc;
use std::thread;

struct BancoDeDados{
    url: String,
}

fn main(){
    let db_pool = Arc::new(BancoDeDados {url: "sqlite://app.db".to_string() });
    let mut handles = vec![];

    // para cada thread, passamos o clone do ponteiro inteligente, permitindo o acesso ao banco de dados a cada uma delas
    for i in 0..3 {
        let db_clone = Arc::clone(&db_pool);

        let handle = thread::spawn(move || {
            println!("Thread {} acessando o banco: {}", i, db_clone.url);
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Thread principal fechando a conexão com: {}", db_pool.url);
}

// Não há cópia de dados: O Rust não duplica a estrutura BancoDeDados. Ela continua em um lugar único no memory heap.
// Contador de Ponteiros: O Arc apenas cria um novo ponteiro apontando para o mesmo endereço e incrementa um contador interno de referências (+1).
// Desalocação Inteligente: Quando cada thread termina, o clone dela é destruído e o contador diminui (-1). O banco de dados só é fechado de verdade quando o contador chegar a zero.