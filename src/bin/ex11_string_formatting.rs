// Exercício 11 - Alocação Dinâmica e Formatação de Strings com format!
// O Conceito
// Em Rust, strings literais (como "texto aqui") são do tipo &str. Elas são estáticas, têm tamanho fixo e são salvas direto no próprio executável. Elas não podem mudar de tamanho.
// Quando precisamos embutir variáveis no meio de um texto (como os contadores updated e deleted), o Rust não sabe de antemão qual será o tamanho final desse texto. Por isso, a macro format! entra em ação:
// - Ela analisa os argumentos em tempo de execução.
// - Solicita um bloco de memória sob medida no sistema operacional (na região da memória chamada Heap).
// - Cria e devolve uma estrutura String novinha que é dona do seu próprio pedaço de memória.

// Desafio Prático
// Vamos simular o gerador de relatórios do seu indexador. Você receberá o nome de uma pasta digitalizada e a quantidade de novos arquivos encontrados, e precisará construir uma string de log dinâmica usando format!.

fn gerar_relatorio_scan(nome_pasta: &str, arquivos_novos: u32) -> String {
    format!(
        "Pasta {} escaneada: {} novas imagens adicionadas",
        nome_pasta, arquivos_novos
    )
}

fn main(){
    let relatorio_manga = gerar_relatorio_scan("Manga Oneshot 00", 137);
    println!("Log 0: {}", relatorio_manga);
}