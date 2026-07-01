// Exercício 06 - União de Erros Diferentes com .map_err() e ?

// O Conceito
// A assinatura de uma função que retorna um Result<Vec<String>, String> significa que, se algo der errado, o erro precisa ser uma String.
// O problema é que o rust é estrito com tipos; diferentes origens do erro possuem diferentes tipos e isso impede o uso direto do operador "?" neles
// A solução elegante é usar o .map_err(|e| e.to_string()). Ele intercepta o erro original (se ele acontecer), transforma-o em uma String limpa e, aí sim, o operador ? consegue lançar esse erro para fora da função de forma correta.

// Desafio Prático
// Simular o fluxo de salvar uma thumbnail no disco: primeiro convertemos uma string para um número inteiro (ID da imagem) e depois tentamos gravar um arquivo simulado. Ambos podem dar erro, e precisamos padronizar tudo para String.

use std::fs::File;
use std::path::Path;

fn processar_id_e_criar_arquivo(id_str: &str, caminho: &str) -> Result<(), String>{
    let id_valido: i32 = id_str
        .parse::<i32>()
        .map_err(|err| format!("ID inválido: {}", err.to_string()))?;

    println!("ID do arquivo validado com sucesso: {}", id_valido);

    let _arquivo = File::create(Path::new(caminho))
        .map_err(|err| format!("Falha ao criar arquivo no SSD: {}", err.to_string()))?;

    Ok(())
}

fn main(){
    let resultado_id_ruim = processar_id_e_criar_arquivo("abc", "testIdRuim.txt");
    println!("Caso 1 Result: {:?}", resultado_id_ruim);

    let resultado_caminho_ruim = processar_id_e_criar_arquivo("123", "/pasta_inexistente/testCaminhoRuim.txt");
    println!("Caso 2 Result: {:?}", resultado_caminho_ruim);

    let resultado_sucesso = processar_id_e_criar_arquivo("42", "testSucesso.txt");
    println!("Caso 3 Result: {:?}", resultado_sucesso);

    // remoção do arquivo de teste
    let _ = std::fs::remove_file("testSucesso.txt");
}