// Exercício 10 - Acumulação em Lote (Batching) vs Queries em Loop

// O Conceito
// Em Rust, em vez de disparar uma ação pesada (como gravar no disco ou deletar do banco) toda vez que encontramos um problema dentro de um loop, nós usamos a memória a nosso favor.
// Nós criamos um vetor mutável vazio (let mut ids_para_deletar = Vec::new();), rodamos o loop apenas adicionando os IDs lá dentro com o .push(). Quando o loop termina, nós temos uma lista limpa. Com essa lista, nós podemos fazer uma única operação em lote (Batch), o que é infinitamente mais rápido e seguro para o banco de dados.

// Desafio Prático
// Você receberá uma lista de arquivos salvos no banco e precisará simular quais arquivos ainda existem no HD. Em vez de deletar um por um dentro do loop, acumule os IDs órfãos em um vetor.

struct ImagemBanco {
    id: i32,
    caminho: String,
}

fn is_file_in_hd(caminho: &str) -> bool{
    !caminho.contains("/deletados/")
}

fn find_deleted_ids(imagens: Vec<ImagemBanco>) -> Vec<i32> {
    let mut ids_to_delete = Vec::new();

    for img in imagens {
        if !is_file_in_hd(&img.caminho){
            ids_to_delete.push(img.id);
        }
    }

    ids_to_delete
}

fn main(){
    let database_list = vec![
        ImagemBanco {id: 1, caminho: "/drawings/study00.jpg".to_string() },
        ImagemBanco {id: 2, caminho: "/deletados/study01.jpg".to_string() },
        ImagemBanco {id: 3, caminho: "/drawings/study02.jpg".to_string() },
        ImagemBanco {id: 4, caminho: "/drawings/study03.jpg".to_string() },
        ImagemBanco {id: 5, caminho: "/deletados/study04.jpg".to_string() },
        ImagemBanco {id: 6, caminho: "/deletados/study05.jpg".to_string() },
        ImagemBanco {id: 7, caminho: "/drawings/study06.jpg".to_string() },        
    ];

    let ids_invalidos = find_deleted_ids(database_list);
    println!("ids a serem deletados: {:?}", ids_invalidos);
}