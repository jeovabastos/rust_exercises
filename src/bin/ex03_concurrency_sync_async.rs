// Exercício 03: Concurrencia e Bloqueios (Misturando Síncrono com Assíncrono)

// Conceito:
// Uma função que é síncrona mas que precisa disparar uma função assíncrona e para isso usamos o block_on, para executar a função assíncrona de dentro do contexto síncrono

// Desafio Prático
// Uma função síncrona que calcula o tamanho de arquivos, mas precisa disparar um log assíncrono toda vez que um arquivo grande for encontrado. Fazemos isso preenchendo o block_on para executar a função assíncrona de dentro do contexto síncrono.

use tokio::runtime::Runtime;

async fn alertar_servidor_async(msg: String){
    println!("Aviso enviado de forma assíncrona: {}", msg);
}

fn varrer_arquivos_sincrono(rt: &Runtime){
    // placeholder de imagens com nome e tamanho ficticios
    let arquivos = vec![("foto_01.png", 500), ("video_01.mp4", 20000), ("podcast.mp3", 11000)];

    for(nome, tamanho) in arquivos{
        if tamanho > 10000 {
            let mensagem = format!("Arquivo grande detectado: {}", nome);

            // aqui o block_on faz o encapsulamento da chamada da função assíncrona
            rt.block_on(alertar_servidor_async(mensagem));
        }
    }
}

fn main(){
    let rt = Runtime::new().unwrap();

    varrer_arquivos_sincrono(&rt);
}

// o que o rt.block_on faz passo a passo:
// Ele entra em ação congelando/pausando a thread síncrona atual.
// Ele assume o controle e joga a Future (alertar_servidor_async) para dentro do motor do Tokio.
// O Tokio executa a função até o fim.
// Assim que a função assíncrona termina, o block_on acorda a thread síncrona original e devolve o fluxo do loop for.