// Exercício 08 - Lógica de Paginação e Metadados

// O Conceito
// Sempre que lidamos com grandes volumes de dados (como milhares de imagens indexadas), não podemos injetar tudo na tela do usuário de uma vez só. Dividimos os dados em "páginas".

// Para implementar isso na prática, precisamos de três variáveis essenciais:
// Limite (Limit): Quantos itens aparecem por página.
// Página (Page): O índice atual da página (geralmente começando em 0).
// Deslocamento (Offset): Quantos itens o banco de dados deve "pular" para começar a ler a página atual.

// Desafio Prático
// Criar um simulador que calcula o offset e o total de páginas baseado na quantidade de arquivos que existem na pasta.

struct InfoPagina {
    offset: u32,
    total_paginas: u32,
}

fn calcular_paginacao(total_itens: u32, pagina_atual: u32, limite: u32) -> InfoPagina {
    let limite_seguro = if limite == 0 {1} else {limite}; // para evitar divisao por zero mais adiante
    let offset = pagina_atual * limite_seguro;
    let total_paginas = (total_itens + limite_seguro - 1) / limite_seguro;

    InfoPagina {
        offset,
        total_paginas
    }
}

fn main(){
    let resultado_p0 = calcular_paginacao(100, 0, 20);
    println!("Página 0, offset: {}, total_paginas: {}", resultado_p0.offset, resultado_p0.total_paginas);

    let resultado_p1 = calcular_paginacao(100, 1, 20);
    println!("Página 1, offset: {}, total_paginas: {}", resultado_p1.offset, resultado_p1.total_paginas);

    let resultado_p2 = calcular_paginacao(25, 2, 10);
    println!("Página 2, offset: {}, total_paginas: {}", resultado_p2.offset, resultado_p2.total_paginas);
}