#[derive(Debug, Clone)]
/* PRUEBA DE ESCRITORIO
    Inserción de ISBNS: [10, 20, 30, 5, 2, 25]
    Insertar 10:
        10

    Insertar 20:
        10
          \
          20

    Insertar 30: ROTACIÓN DD → rotar_izquierda(10)
        20
       /  \
      10  30

    Insertar 5:
        20
       /  \
      10  30
      /
     5

    Insertar 2: ROTACIÓN II → rotar_derecha(10)
        20
       /  \
      5   30
     / \
    2  10
    Insertar 25:
          20
         /  \
        5   30
       / \  /
      2  10 25
 Porque es necesario usar .take()?
 Porque en Rust, cada valor tiene un único dueño (ownership). Dentro de una función de rotación, 
 los hijos del nodo son parte de la estructura, por lo que no se pueden mover directamenteel compilador lo prohíbe
 .take() resuelve esto extrayendo el valor del Option y dejando None en su lugar, transfiriendo el ownership de forma válida.
 Sin .take(), una asignación directa como let x = y.izquierdo causaría un error de "move out of borrowed content". 
 Por eso .take() es la herramienta correcta para reorganizar punteros en estructuras de árbol.
*/
struct Libro {
    isbn: u32,
    titulo: String,
}
struct Estadisticas {
    altura: i32,
    total_nodos: u32,
    isbn_mas_alto: Option<Libro>,
}
struct Nodo {
    libro: Libro,
    izquierdo: Option<Box<Nodo>>,  // Box: aloja el hijo en el heap para tamaño dinámico
    derecho: Option<Box<Nodo>>,    // Option: puede o no existir un hijo (None = vacío)
    altura: i32,
}

impl Nodo {
    fn nuevo(libro: Libro) -> Self {
        Nodo {
            libro,
            izquierdo: None,
            derecho: None,
            altura: 1, // Todo nodo nuevo es una hoja, altura = 1
        }
    }
}

// as_ref() convierte &Option<Box<Nodo>> a Option<&Box<Nodo>> sin tomar ownership
// map_or devuelve 0 si es None, o la altura del nodo si existe
fn obtener_altura(nodo: &Option<Box<Nodo>>) -> i32 {
    nodo.as_ref().map_or(0, |n| n.altura)
}

// Recalcula la altura del nodo como 1 + max(altura_izq, altura_der)
fn actualizar_altura(nodo: &mut Nodo) {
    nodo.altura = 1 + std::cmp::max(
        obtener_altura(&nodo.izquierdo),
        obtener_altura(&nodo.derecho),
    );
}

// Factor de balance: positivo = cargado a la izquierda, negativo = a la derecha
// Si |balance| > 1, el árbol está desbalanceado y necesita rotación
fn obtener_balance(nodo: &Nodo) -> i32 {
    obtener_altura(&nodo.izquierdo) - obtener_altura(&nodo.derecho)
}

// Rotación simple a la derecha (caso Izquierda-Izquierda)
// take() extrae el valor del Option dejando None en su lugar,
// necesario porque Rust no permite mover un valor que está "prestado" dentro de una estructura
fn rotar_derecha(mut y: Box<Nodo>) -> Box<Nodo> {
    let mut x = y.izquierdo.take().expect("Hijo izquierdo ausente"); // take() transfiere ownership
    y.izquierdo = x.derecho.take(); // El subárbol derecho de x pasa a ser hijo izquierdo de y
    actualizar_altura(&mut y);
    x.derecho = Some(y);            // y baja, x sube como nueva raíz
    actualizar_altura(&mut x);
    x
}

// Rotación simple a la izquierda (caso Derecha-Derecha)
fn rotar_izquierda(mut x: Box<Nodo>) -> Box<Nodo> {
    let mut y = x.derecho.take().expect("Hijo derecho ausente");
    x.derecho = y.izquierdo.take(); // El subárbol izquierdo de y pasa a ser hijo derecho de x
    actualizar_altura(&mut x);
    y.izquierdo = Some(x);          // x baja, y sube como nueva raíz
    actualizar_altura(&mut y);
    y
}

// Inserta recursivamente y rebalancea al retornar (post-order)
fn insertar(nodo_opt: Option<Box<Nodo>>, libro: Libro) -> Box<Nodo> {
    let mut nodo = match nodo_opt {
        None => return Box::new(Nodo::nuevo(libro)), // Caso base: posición encontrada
        Some(n) => n,
    };

    let isbn_nuevo = libro.isbn;

    // Búsqueda binaria: menor va a la izquierda, mayor a la derecha
    if isbn_nuevo < nodo.libro.isbn {
        nodo.izquierdo = Some(insertar(nodo.izquierdo.take(), libro));
    } else if isbn_nuevo > nodo.libro.isbn {
        nodo.derecho = Some(insertar(nodo.derecho.take(), libro));
    } else {
        return nodo; // ISBN duplicado: no se inserta
    }

    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    // Caso II (Izquierda-Izquierda): rotación simple derecha
    if balance > 1 && isbn_nuevo < nodo.izquierdo.as_ref().unwrap().libro.isbn {
        return rotar_derecha(nodo);
    }
    // Caso DD (Derecha-Derecha): rotación simple izquierda
    if balance < -1 && isbn_nuevo > nodo.derecho.as_ref().unwrap().libro.isbn {
        return rotar_izquierda(nodo);
    }
    // Caso ID (Izquierda-Derecha): rotación doble
    if balance > 1 && isbn_nuevo > nodo.izquierdo.as_ref().unwrap().libro.isbn {
        let hijo_izq = nodo.izquierdo.take().unwrap();
        nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
        return rotar_derecha(nodo);
    }
    // Caso DI (Derecha-Izquierda): rotación doble
    if balance < -1 && isbn_nuevo < nodo.derecho.as_ref().unwrap().libro.isbn {
        let hijo_der = nodo.derecho.take().unwrap();
        nodo.derecho = Some(rotar_derecha(hijo_der));
        return rotar_izquierda(nodo);
    }
    nodo
}
// Imprime el árbol en orden inverso (derecha - raíz - izquierda)
// Visualmente muestra el árbol rotado 90° con indentación por nivel
fn imprimir(nodo: &Option<Box<Nodo>>, nivel: usize) {
    if let Some(n) = nodo {
        imprimir(&n.derecho, nivel + 1); // Primero el subárbol derecho (valores mayores)
        println!("{:indent$}[ISBN: {}] {}", "", n.libro.isbn, n.libro.titulo, indent = nivel * 4);
        imprimir(&n.izquierdo, nivel + 1); // Luego el subárbol izquierdo (valores menores)
    }
}
/*Búsqueda binaria eficiente O(log n) aprovechando la propiedad del AVL
  Retorna una referencia &Libro para no copiar ni tomar ownership del dato
 Si el árbol está vacío o el ISBN no existe, retorna None */
fn buscar(nodo: &Option<Box<Nodo>>, isbn: u32) -> Option<&Libro> {
    match nodo {
        None => None,// Caso base: ISBN no encontrado
        Some(n) => {
            if isbn == n.libro.isbn {
                Some(&n.libro) // Encontrado: retorna referencia
            } else if isbn < n.libro.isbn {
                buscar(&n.izquierdo, isbn) // Buscar en subárbol izquierdo
            } else {
                buscar(&n.derecho, isbn)  // Buscar en subárbol derecho
            }
        }
    }
}
fn eliminar(nodo_opt: Option<Box<Nodo>>, isbn: u32) -> Option<Box<Nodo>> {
    let mut nodo = match nodo_opt {
        None => return None, // ISBN no encontrado
        Some(n) => n,
    };

    if isbn < nodo.libro.isbn {
        // Buscar en subárbol izquierdo
        nodo.izquierdo = eliminar(nodo.izquierdo.take(), isbn);
    } else if isbn > nodo.libro.isbn {
        // Buscar en subárbol derecho
        nodo.derecho = eliminar(nodo.derecho.take(), isbn);
    } else {
        // Nodo encontrado 
        match (nodo.izquierdo.take(), nodo.derecho.take()) {
            // Caso 1: nodo hoja
            (None, None) => return None,
            // Caso 2a: solo hijo derecho
            (None, Some(der)) => return Some(der),
            // Caso 2b: solo hijo izquierdo
            (Some(izq), None) => return Some(izq),
            // Caso 3: dos hijos — buscar sucesor in-orden
            (Some(izq), Some(der)) => {
                // El sucesor es el mínimo del subárbol derecho
                let (sucesor, nuevo_der) = tomar_minimo(der);
                nodo.libro = sucesor.libro;
                nodo.izquierdo = Some(izq);
                nodo.derecho = nuevo_der;
            }
        }
    }

    // Actualizar altura y rebalancear
    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    // Casos de rotación
    if balance > 1 && obtener_balance(nodo.izquierdo.as_ref().unwrap()) >= 0 {
        return Some(rotar_derecha(nodo));
    }
    if balance > 1 && obtener_balance(nodo.izquierdo.as_ref().unwrap()) < 0 {
        let hijo_izq = nodo.izquierdo.take().unwrap();
        nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
        return Some(rotar_derecha(nodo));
    }
    if balance < -1 && obtener_balance(nodo.derecho.as_ref().unwrap()) <= 0 {
        return Some(rotar_izquierda(nodo));
    }
    if balance < -1 && obtener_balance(nodo.derecho.as_ref().unwrap()) > 0 {
        let hijo_der = nodo.derecho.take().unwrap();
        nodo.derecho = Some(rotar_derecha(hijo_der));
        return Some(rotar_izquierda(nodo));
    }

    Some(nodo)
}

// Extrae el nodo mínimo (sucesor in-orden) del subárbol dado y devuelve el nodo mínimo junto con el nuevo subárbol sin ese nodo
fn tomar_minimo(nodo: Box<Nodo>) -> (Box<Nodo>, Option<Box<Nodo>>) {
    match nodo {
        mut n if n.izquierdo.is_none() => {
            let der = n.derecho.take();
            (n, der)
        }
        mut n => {
            let (minimo, nuevo_izq) = tomar_minimo(n.izquierdo.take().unwrap());
            n.izquierdo = nuevo_izq;
            actualizar_altura(&mut n);
            (minimo, Some(n))
        }
    }
}
fn obtener_estadisticas(nodo: &Option<Box<Nodo>>) -> Estadisticas {
    match nodo {
        None => Estadisticas {
            altura: 0,
            total_nodos: 0,
            isbn_mas_alto: None,
        },
        Some(n) => {
            let stats_izq = obtener_estadisticas(&n.izquierdo);
            let stats_der = obtener_estadisticas(&n.derecho);

            // El ISBN más alto siempre está en el extremo derecho del árbol AVL
            let isbn_mas_alto = if stats_der.isbn_mas_alto.is_some() {
                stats_der.isbn_mas_alto
            } else {
                Some(n.libro.clone())
            };

            Estadisticas {
                altura: n.altura,
                total_nodos: 1 + stats_izq.total_nodos + stats_der.total_nodos,
                isbn_mas_alto,
            }
        }
    }
}

fn main() {
    let mut raiz: Option<Box<Nodo>> = None;
    let datos = vec![
        (10, "El Quijote"), (20, "1984"), (30, "Hamlet"),
        (5, "Fahrenheit 451"), (2, "La Odisea"), (25, "El Principito"),
    ];
 println!("--- Sistema de Inventario de Librería (AVL) ---");
    for (isbn, titulo) in datos {
        let libro = Libro { isbn, titulo: titulo.to_string() };
        raiz = Some(insertar(raiz.take(), libro));
    }

    imprimir(&raiz, 0);
    
    // --- ESPACIO PARA TUS PRUEBAS ---
    //Pruebas de búsqueda
 println!("--- Pruebas de las nuevas funciones ---");
 match buscar(&raiz, 25) {
    Some(libro) => println!("Encontrado: [ISBN: {}] {}", libro.isbn, libro.titulo),
    None => println!("Libro no encontrado."),
 }

 match buscar(&raiz, 99) {
    Some(libro) => println!("Encontrado: [ISBN: {}] {}", libro.isbn, libro.titulo),
    None => println!("Libro no encontrado."),
 }
 //pruebas de eliminació
 println!("\n--- Eliminando ISBN 5 (nodo con dos hijos) ---");
 raiz = eliminar(raiz.take(), 5);
 imprimir(&raiz, 0);

 println!("\n--- Eliminando ISBN 30 (nodo hoja) ---");
 raiz = eliminar(raiz.take(), 30);
 imprimir(&raiz, 0);
 
 println!("\n--- Eliminando ISBN 99 (no existe) ---");
 raiz = eliminar(raiz.take(), 99);
 imprimir(&raiz, 0);
 //- Estadísticas
 println!("\n--- Estadísticas del Árbol ---");
 let stats = obtener_estadisticas(&raiz);
 println!("Altura total del árbol: {}", stats.altura);
 println!("Total de nodos: {}", stats.total_nodos);
 match stats.isbn_mas_alto {
    Some(libro) => println!("ISBN más alto: [ISBN: {}] {}", libro.isbn, libro.titulo),
    None => println!("Árbol vacío."),
 }
}