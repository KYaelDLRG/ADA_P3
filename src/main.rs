use std::cmp;
use std::time::Instant;
use rand::Rng;

/* 
 * ============================================================================
 * ANATOMÍA DEL ALGORITMO: DIVIDE Y VENCERÁS (DaC)
 * ============================================================================
 * Este código implementa la solución al problema del Máximo Subarreglo Contiguo
 * utilizando un enfoque recursivo de "Divide y Vencerás".
 * 
 * La estrategia se divide en tres fases críticas:
 * 1. DIVIDIR: El arreglo se fragmenta en dos mitades (Izquierda y Derecha).
 * 2. VENCER: Se busca recursivamente el subarreglo máximo en cada mitad.
 * 3. COMBINAR: Se evalúa una tercera posibilidad: que el subarreglo máximo
 *    cruce el punto medio del arreglo actual.
 * ============================================================================
 */

/// 🛠️ FUNCIÓN AUXILIAR: Cálculo del Cruce (max_cruce)
/// ---------------------------------------------------------------------------
/// ¿Por qué es necesaria?
/// Al dividir el arreglo, el subarreglo máximo puede estar completamente a la 
/// izquierda, completamente a la derecha, o EMPEZAR en la izquierda y TERMINAR 
/// en la derecha (cruzando el medio). Esta función resuelve ese tercer caso.
/// 
/// Lógica: Busca la suma máxima desde el medio hacia la izquierda y desde el 
/// medio hacia la derecha de forma independiente, y luego las suma.
fn max_cruce(a: &[i32], izq: usize, mid: usize, der: usize) -> i32 {
    // Escaneo hacia la izquierda
    let mut suma_izq = i32::MIN;
    let mut suma_actual = 0;
    for i in (izq..=mid).rev() {
        suma_actual += a[i];
        if suma_actual > suma_izq {
            suma_izq = suma_actual;
        }
    }

    // Escaneo hacia la derecha
    let mut suma_der = i32::MIN;
    suma_actual = 0;
    for j in (mid + 1)..=der {
        suma_actual += a[j];
        if suma_actual > suma_der {
            suma_der = suma_actual;
        }
    }

    // Combinación: La suma máxima cruzada es la unión de ambas extensiones
    suma_izq + suma_der
}

/// 🔄 FUNCIÓN RECURSIVA: Corazón del Divide y Vencerás
/// ---------------------------------------------------------------------------
/// Aquí interviene la RECURSIVIDAD. El algoritmo se llama a sí mismo para 
/// resolver versiones más pequeñas del mismo problema hasta llegar al caso base.
fn max_subarreglo_dac(a: &[i32], izq: usize, der: usize) -> i32 {
    // 🚩 CASO BASE (Punto de parada de la recursión)
    // Cuando el subarreglo tiene solo un elemento, la suma máxima es el elemento mismo.
    if izq == der {
        return a[izq];
    }

    // 1️⃣ DIVIDIR
    // Calculamos el punto medio para segmentar el dominio.
    let mid = izq + (der - izq) / 2;

    // 2️⃣ VENCER (LLAMADAS RECURSIVAS)
    // Invocamos recursivamente la función para cada mitad. 
    // Estas llamadas generan el árbol de ejecución logarítmico.
    let max_izq = max_subarreglo_dac(a, izq, mid);
    let max_der = max_subarreglo_dac(a, mid + 1, der);

    // 3️⃣ COMBINAR (TRABAJO LINEAL)
    // Calculamos el caso crítico del cruce utilizando la función auxiliar.
    let max_cruzado = max_cruce(a, izq, mid, der);

    // RESULTADO FINAL: 
    // El máximo absoluto de las tres rutas posibles (Izq, Der o Cruce).
    cmp::max(cmp::max(max_izq, max_der), max_cruzado)
}

/// 📦 ENVOLVENTE (Wrapper)
/// Facilita la interacción con el usuario ocultando los índices internos.
fn resolver_max_subarreglo(a: &[i32]) -> i32 {
    if a.is_empty() { return 0; }
    max_subarreglo_dac(a, 0, a.len() - 1)
}

fn main() {
    println!("🌌 INICIANDO VALIDACIÓN DEL MÁXIMO SUBARREGLO (DaC) 🌌\n");

    println!("--- 🧪 Casos de Prueba Obligatorios ---");
    let casos_basicos = vec![
        (vec![-2, 1, -3, 4, -1, 2, 1, -5, 4], 6),
        (vec![-1, -2, -3, -4], -1),
        (vec![5, 4, -1, 7, 8], 23),
        (vec![1], 1),
        (vec![2, -1, 2, 3, 4, -1], 10),
    ];

    for (i, (arreglo, esperado)) in casos_basicos.iter().enumerate() {
        let resultado = resolver_max_subarreglo(arreglo);
        let check = if resultado == *esperado { "✅ CUMPLE" } else { "❌ FALLA" };
        println!("[Caso {}] Reultado: {} | Esperado: {} | {}", i + 1, resultado, esperado, check);
    }

    println!("\n--- 🚀 Pruebas de Estrés y Escalabilidad ---");
    let tamanos = [10, 100, 1000, 10000];
    let mut rng = rand::thread_rng();

    for n in tamanos.iter() {
        let mut arreglo_aleatorio = Vec::with_capacity(*n);
        for _ in 0..*n {
            arreglo_aleatorio.push(rng.gen_range(-10000..=10000));
        }

        let inicio = Instant::now();
        let resultado = resolver_max_subarreglo(&arreglo_aleatorio);
        let duracion = inicio.elapsed();

        println!("N={:<6} | Suma: {:<8} | Tiempo: {:.4} ms", n, resultado, duracion.as_secs_f64() * 1000.0);
    }
    
    println!("\n✨ Proceso Finalizado. El algoritmo ha vencido a la complejidad.");
}