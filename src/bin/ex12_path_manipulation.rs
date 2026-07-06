// Exercício 12 - Tipagem Semântica com Path e PathBuf
// O Conceito
// Uma String comum aceita qualquer texto: "Olá Mundo", "#@$%!" ou um caminho de arquivo verdadeiro como "/home/user/imagem.png". Se passarmos strings comuns para funções do sistema operacional, corremos o risco de gerar falhas graves caso o texto contenha caracteres ilegais.
// O Rust resolve isso criando tipos específicos para caminhos do sistema operacional:
// - Path: Uma referência imutável e de tamanho fixo para um caminho (equivalente ao &str das strings).
// - PathBuf: Uma estrutura mutável que vive na Heap, ideal para criar, estender e modificar caminhos de arquivos dinamicamente (equivalente à String).
// - Ao instanciar um Path, o Rust garante que qualquer operação subsequente (como o método .exists(), que acessa o HD) seja feita usando as regras de codificação corretas do sistema operacional rodando no momento (seja Linux, Windows ou macOS).

// Desafio Prático
// Criar um utilitário que recebe o caminho de uma imagem e simula a criação do caminho da sua miniatura correspondente, adicionando uma extensão extra, usando PathBuf.

use std::path::{Path, PathBuf};

fn gerar_caminho_thumbnail(caminho_original: &str) -> String {
    let path = Path::new(caminho_original);

    let mut caminho_thumb = PathBuf::from(path);

    caminho_thumb.set_extension("thumb.jpg");
    caminho_thumb.to_string_lossy().to_string()

    // sobre a ausência do ; no final da linha acima:
    // Sem o ponto e vírgula ( ; ): A linha é tratada como uma Expressão. Isso significa que ela calcula o valor final e retorna esse resultado automaticamente para quem chamou a função. É o equivalente a escrever return caminho_thumb.to_string_lossy().to_string(); em linguagens tradicionais.
    // Com o ponto e vírgula ( ; ): A linha vira uma Instrução (statement). O Rust calcula o valor, joga ele fora, e retorna o tipo (), que é o tipo vazio (chamado de unit type).
}

fn main(){
    let thumb_manga = gerar_caminho_thumbnail("/home/kamisama/mangas/page_00.png");
    println!("Thumbnail 0: {}", thumb_manga);
}