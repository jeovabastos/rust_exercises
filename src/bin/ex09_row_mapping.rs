// O Conceito
// Quando fazemos uma busca no banco de dados, o resultado bruto vem como uma coleção de bytes, textos e números soltos. Em linguagens antigas, você precisava ler coluna por coluna manualmente (resultado.get_string(0), resultado.get_int(1)), o que gera códigos gigantescos e fáceis de quebrar se você mudar a ordem do SELECT.
// O Rust resolve isso elegantemente usando macros de macro-derivação (#[derive(...)]). No caso do SQLx, a trait FromRow instrui o compilador a ler os nomes dos campos da sua estrutura e, em tempo de compilação/execução, gerar o código que puxa os dados das colunas certas automaticamente.

// Desafio Prático
// Vamos simular o comportamento de um conversor automático de banco de dados.

struct LinhaBancoSimulada {
    id: i32,
    caminho: String,
    notas: Option<String>,
}

#[derive(Debug, PartialEq)]
struct EntradaImagem {
    id: i32,
    caminho_arquivo: String,
    anotacoes: String,
}

trait DoBanco {
    fn converter_linha(linha: LinhaBancoSimulada) -> Self;
}

impl DoBanco for EntradaImagem {
    fn converter_linha(linha: LinhaBancoSimulada) -> Self {
        EntradaImagem {
            id: linha.id,
            caminho_arquivo: linha.caminho,
            anotacoes: linha.notas.unwrap_or_else(|| "".to_string()), // converter o Option<String> em uma String vazia caso seja None.
        }
    }
}

fn main(){
    let linha_01 = LinhaBancoSimulada{
        id: 1,
        caminho: "/home/user/foto.jpg".to_string(),
        notas: Some("Paisagem".to_string()),
    };

    let linha_02 = LinhaBancoSimulada{
        id: 2,
        caminho: "/home/user/fotoxyz.jpg".to_string(),
        notas: None,
    };

    let imagem_01 = EntradaImagem::converter_linha(linha_01);
    let imagem_02 = EntradaImagem::converter_linha(linha_02);

    println!("Imagem_01 mapeada: {:?}", imagem_01);
    println!("Imagem_02 mapeada: {:?}", imagem_02);
}