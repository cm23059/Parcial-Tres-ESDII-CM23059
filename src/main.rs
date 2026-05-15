#[derive(Debug, Clone)]
struct Vuelo {
    id: String,
    altitud: u32, // Este será nuestra clave (key)
}

struct Nodo {
    vuelo: Vuelo,
    /*Se usa Box<Nodo> porque en rust se necesita conocer el tamaño exacto de cada tipo 
    de dato durante se compila para poder reservar el espacio en la pila y que no ocurra
    un error de espacio infinito*/
    izquierdo: Option<Box<Nodo>>,
    derecho: Option<Box<Nodo>>,
    altura: i32,
}

impl Nodo {
    fn nuevo(vuelo: Vuelo) -> Self {
        Nodo {
            vuelo,
            izquierdo: None,
            derecho: None,
            altura: 1,
        }
    }
}

// --- UTILIDADES DE BALANCEO (NO MODIFICAR) ---

fn obtener_altura(nodo: &Option<Box<Nodo>>) -> i32 {
    nodo.as_ref().map_or(0, |n| n.altura)
}

fn actualizar_altura(nodo: &mut Nodo) {
    nodo.altura = 1 + std::cmp::max(
        obtener_altura(&nodo.izquierdo),
        obtener_altura(&nodo.derecho),
    );
}

fn obtener_balance(nodo: &Nodo) -> i32 {
    obtener_altura(&nodo.izquierdo) - obtener_altura(&nodo.derecho)
}
/*.take() extrae el valor de Box<Nodo> ya que es una referencia mutable y en lugar del valor 
deja None por seguridad para no dejar un puntero sin vacío*/
fn rotar_derecha(mut y: Box<Nodo>) -> Box<Nodo> {
    let mut x = y.izquierdo.take().expect("Error de radar");
    y.izquierdo = x.derecho.take();
    actualizar_altura(&mut y);
    x.derecho = Some(y);
    actualizar_altura(&mut x);
    x
}

fn rotar_izquierda(mut x: Box<Nodo>) -> Box<Nodo> {
    let mut y = x.derecho.take().expect("Error de radar");
    x.derecho = y.izquierdo.take();
    actualizar_altura(&mut x);
    y.izquierdo = Some(x);
    actualizar_altura(&mut y);
    y
}

// --- FUNCIÓN DE INSERCIÓN ---

fn insertar(nodo_opt: Option<Box<Nodo>>, vuelo: Vuelo) -> Box<Nodo> {
    let  altitudDelVuelo = vuelo.altitud;
    let mut nodo = match nodo_opt {
        None => return Box::new(Nodo::nuevo(vuelo)),
        Some(n) => n,
    };

    if altitudDelVuelo < nodo.vuelo.altitud {
        nodo.izquierdo = Some(insertar(nodo.izquierdo.take(), vuelo));
    } else if altitudDelVuelo> nodo.vuelo.altitud {
        nodo.derecho = Some(insertar(nodo.derecho.take(), vuelo));
    } else {
        return nodo; 
    }

    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);

    // Caso Izquierda-Izquierda
    if balance > 1 && altitudDelVuelo < nodo.izquierdo.as_ref().unwrap().vuelo.altitud {
        return rotar_derecha(nodo);
    }
    // Caso Derecha-Derecha
    if balance < -1 && altitudDelVuelo > nodo.derecho.as_ref().unwrap().vuelo.altitud {
        return rotar_izquierda(nodo);
    }
    // Caso Izquierda-Derecha
    if balance > 1 && altitudDelVuelo > nodo.izquierdo.as_ref().unwrap().vuelo.altitud {
        let hijo_izq = nodo.izquierdo.take().unwrap();
        nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
        return rotar_derecha(nodo);
    }
    // Caso Derecha-Izquierda
    if balance < -1 && altitudDelVuelo < nodo.derecho.as_ref().unwrap().vuelo.altitud {
        let hijo_der = nodo.derecho.take().unwrap();
        nodo.derecho = Some(rotar_derecha(hijo_der));
        return rotar_izquierda(nodo);
    }
    
    nodo
}

// Metodos Del Parcial
//FASE 2
fn buscar_vuelo(nodo: &Option<Box<Nodo>>, altitud: u32) -> Option<&Vuelo> {
    match nodo {
        None => None,
        Some(n) => {
            if altitud == n.vuelo.altitud {
                Some(&n.vuelo)
            } else if altitud < n.vuelo.altitud {
                buscar_vuelo(&n.izquierdo, altitud)
            } else {
                buscar_vuelo(&n.derecho, altitud)
            }
        }
    }
}
//FASE 3
fn eliminar_vuelo(nodo_opt: Option<Box<Nodo>>, altitud: u32) -> Option<Box<Nodo>> {
    let mut nodo = match nodo_opt {
        None => return None, 
        Some(n) => n,
    };
    if altitud < nodo.vuelo.altitud {
        nodo.izquierdo = eliminar_vuelo(nodo.izquierdo.take(), altitud);
    } else if altitud > nodo.vuelo.altitud {
        nodo.derecho = eliminar_vuelo(nodo.derecho.take(), altitud);
    } else {
        if nodo.izquierdo.is_none() {
            return nodo.derecho; 
        } else if nodo.derecho.is_none() {
            return nodo.izquierdo; 
        }
        let mut predecesor = nodo.izquierdo.as_ref().unwrap();
        while let Some(ref der) = predecesor.derecho {
            predecesor = der;
        }
        let vuelo_predecesor = predecesor.vuelo.clone();

        nodo.vuelo = vuelo_predecesor;
       nodo.izquierdo = eliminar_vuelo(nodo.izquierdo.take(), nodo.vuelo.altitud);
    }
    actualizar_altura(&mut nodo);
    let balance = obtener_balance(&nodo);
    if balance > 1 {
        if obtener_balance(nodo.izquierdo.as_ref().unwrap()) >= 0 {
            return Some(rotar_derecha(nodo));
        } else {
            let hijo_izq = nodo.izquierdo.take().unwrap();
            nodo.izquierdo = Some(rotar_izquierda(hijo_izq));
            return Some(rotar_derecha(nodo));
        }
    }
    if balance < -1 {
        if obtener_balance(nodo.derecho.as_ref().unwrap()) <= 0 {
            return Some(rotar_izquierda(nodo));
        } else {
            let hijo_der = nodo.derecho.take().unwrap();
            nodo.derecho = Some(rotar_derecha(hijo_der));
            return Some(rotar_izquierda(nodo));
        }
    }

    Some(nodo)
}
//Fase 4, Opcion A
fn vuelos_en_rango(nodo: &Option<Box<Nodo>>, min: u32, max: u32) -> usize {
    match nodo {
        None => 0,
        Some(n) => {
            let mut contador = 0;
            if n.vuelo.altitud >= min && n.vuelo.altitud <= max {
                contador += 1;
            }
            if n.vuelo.altitud > min {
                contador += vuelos_en_rango(&n.izquierdo, min, max);
            }
            if n.vuelo.altitud < max {
                contador += vuelos_en_rango(&n.derecho, min, max);
            }
            contador
        }
    }
}
fn main() {
    let mut radar: Option<Box<Nodo>> = None;
    
    // Simulación de entrada de vuelos
    let datos = vec![
        ("AV123", 5000), ("UA456", 3000), ("IB101", 2000),
        ("AF999", 4000), ("TA222", 3500), ("AM777", 6000),
    ];

    for (id, alt) in datos {
        let v = Vuelo { id: id.to_string(), altitud: alt };
        radar = Some(insertar(radar.take(), v));
    }

    println!("--- Radar de Control Aéreo (AVL) ---");
    // Aquí el estudiante debe invocar sus funciones de búsqueda y eliminación
    if let Some(v) = buscar_vuelo(&radar, 4000) {
        println!("Vuelo encontrado: ID {} a {} pies.", v.id, v.altitud);
    }

    let proximos = vuelos_en_rango(&radar, 3000, 4500);
    println!("Alerta: {} aviones detectados entre 3000 y 4500 pies.", proximos);

    println!("El vuelo IB101 (2000 pies) ha aterrizado.");
    radar = eliminar_vuelo(radar.take(), 2000);

    if buscar_vuelo(&radar, 2000).is_none() {
        println!("Confirmación: Espacio aéreo liberado a 2000 pies.");
    }
}
