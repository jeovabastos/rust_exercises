// Exercício 01 - Anonymous Lifetimes ('_) e Segurança em Threads

// O Conceito:
// Em Rust, referências temporárias (representadas por '_ ou 'a) têm um tempo de vida limitado e são destruídas assim que a função onde foram criadas termina.

// Para acalmar o compilador, tiramos uma cópia própria dos dados usando o método `.clone()` ANTES de abrir a thread. Assim, a thread leva um dado que é dono de si mesmo, eliminando o risco de acessar uma memória que já foi destruída.

use std::thread;

// Representa a configuração globa
struct Config {
    versao: String,
}

// Guarda uma REFERÊNCIA temporária para a configuração
struct EstadoTemporario<'a> {
    config: &'a Config,
}

fn exec_tarefa_pesada(state: EstadoTemporario<'_>){
    // clone apenas dos dados que a thread precisa usar
    let versao_copiada = state.config.versao.clone();

    let handle = thread::spawn(move || {
        println!("Processando na thread com a versão do app: {}", versao_copiada);
    });

    handle.join().unwrap();
}

fn main(){
    // dado original na memoria
    let config_global = Config {versao: "1.0.0".to_string()};
    
    // estado temporario que aponta para o dado original
    let estado = EstadoTemporario {config: &config_global};

    exec_tarefa_pesada(estado);
}