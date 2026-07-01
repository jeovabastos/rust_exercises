// Exercício 04 - Tratamento Fluido de Option (Sem dar crash no App)

// O Conceito
// Em Rust, quando uma informação pode ou não existir, o compilador nos entrega um Option. Em linguagens tradicionais, acessar um dado que não existe gera o famoso erro de ponteiro nulo (NullPointerException).
// Para evitar isso sem encher o código com blocos de if/else ou dar um crash forçado usando .unwrap(), o Rust oferece métodos funcionais elegantes:
// .map(...): Funciona como um "filtro transformador". Se o dado existir, ele aplica a função que você escreveu dentro dele. Se não existir, ele não faz nada e passa direto.
// .unwrap_or_else(...): É o nosso plano de segurança (fallback). Ele só entra em ação se o dado realmente for nulo/inexistente. Ele é chamado de lazy (preguiçoso) porque só gasta memória criando o valor padrão se for estritamente necessário.

// Desafio Prático
// Carregar o apelido customizado de um álbum. Se o usuário não definiu um apelido, o app deve gerar automaticamente uma versão em letras minúsculas do nome original da pasta.

struct Album {
    nome_pasta: String,
    apelido_customizado: Option<String>,
}

// o uso do &Album indica que estamos passando apenas uma referência, não o objeto em si
fn obter_nome_exibicao(album: &Album) -> String{
    album.apelido_customizado
        .as_ref()
        .map(|apelido| apelido.to_uppercase())
        .unwrap_or_else(|| album.nome_pasta.to_lowercase())
}

fn main(){
    let album_com_apelido = Album {
        nome_pasta: "trabalho_final".to_string(),
        apelido_customizado: Some("Meu mangá".to_string()),
    };

    let album_sem_apelido = Album {
        nome_pasta: "trabalho_em_andamento".to_string(),
        apelido_customizado: None,
    };

    println!("Nome 1: {}", obter_nome_exibicao(&album_com_apelido));
    println!("Nome 2: {}", obter_nome_exibicao(&album_sem_apelido));
}

