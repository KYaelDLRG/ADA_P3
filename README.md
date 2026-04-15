# 🌌 ADA P3: El Despertar de la Recursividad

Bienvenido al reporte técnico de la **Práctica 3**, una odisea a través del paradigma de **Divide y Vencerás**. Aquí, la elegancia de la recursividad se encuentra con el rendimiento bruto para conquistar el problema del **Máximo Subarreglo Contiguo**.

---

## 📜 La Misión: Máximo Subarreglo
El desafío consiste en identificar el subarreglo contiguo no vacío cuya suma sea la mayor posible dentro de un conjunto de datos $A[0..n-1]$.

### ⚔️ Reglas de Compromiso
- **Paradigma**: Divide y Vencerás (DaC).
- **Estructura**: Implementación 100% recursiva (sin ciclos en la lógica principal).
- **Función Sagrada**: Obligatoriedad de `max_cruce(A, izq, mid, der)`.
- **Restricciones**: $n \le 10^5$, valores entre $-10^4$ y $10^4$.
- **Prohibiciones**: Prohibido el uso de Fuerza Bruta ($O(n^2)$) o Algoritmo de Kadane ($O(n)$).

---

## 🛠️ La Odisea de la Construcción (Instalación)

Todo ingeniero se enfrenta a desafíos antes de escribir la primera línea de código. La preparación del entorno para Rust fue nuestra primera gran batalla.

### 1. El Desafío de las Build Tools
Para que el compilador de Rust (`rustc`) pueda forjar binarios en Windows, requiere las herramientas de construcción de C++. 

> [!IMPORTANT]
> **Lección de la Odisea**: Tras una búsqueda exhaustiva, se determinó que la clave reside en descargar las **Visual Studio Build Tools 2022**.
> 👉 [Santuario de Enlaces (Gist)](https://gist.github.com/Mr-Precise/9967e3fcf03f2df0282b76841d2f3876)

### 2. El Juramento de C++
Al instalar, no basta con ejecutar el instalador. Para garantizar la compatibilidad con Rust, es imperativo seleccionar **únicamente** la casilla:
✅ **"Desarrollo para el escritorio con C++"** (*Desktop development with C++*).

### 3. Invocación de Rust
Con el yunque de C++ listo, instala Rust a través de [rustup.rs](https://rustup.rs/).

---

## 🧠 Anatomía del Algoritmo

El algoritmo Divide y Vencerás no es solo código; es una estrategia de fragmentación y conquista coordinada.

### 🧬 Las Tres Fases
1. **DIVIDIR**: El arreglo se rompe por el `mid`. Esto reduce la complejidad del problema a la mitad en cada paso.
2. **VENCER (Recursividad)**: Se llama a la función sobre sí misma para la izquierda y la derecha. Estas llamadas son las que generan la profundidad logarítmica del árbol.
3. **COMBINAR (El Cruce)**: Aquí interviene `max_cruce`. Es vital porque detecta subarreglos que nacen en una mitad y mueren en la otra.

### 🧩 ¿Por qué cada parte es vital?
- **El Punto Medio**: Evita el desbordamiento y garantiza que el árbol de recursión sea balanceado.
- **El Caso Base**: Cuando `izq == der`, la recursión se detiene. Sin esto, el algoritmo caería en un abismo infinito.
- **El Escaneo de Cruce**: Es la única parte lineal ($O(n)$) del algoritmo, encargada de verificar el centro.

```mermaid
graph TD
    A["Arreglo A[I..D]"] --> B["Recursión Izq A[I..M]"]
    A --> C["Recursión Der A[M+1..D]"]
    A --> D["Escaneo Lineal de Cruce"]
    B --> E["Comparación de Resultados"]
    C --> E
    D --> E
    E --> F["Suma Máxima Final"]
```

---

## 🛰️ El Trazado (Trace Step-by-Step)
Visualicemos el flujo con `[2, -1, 3]`:

1. **Llamada Raíz**: `dividir(0, 2)`.
2. **Hijo Izquierdo**: `dividir(0, 1)`.
   - `Caso Base(0)` -> Retorna **2**.
   - `Caso Base(1)` -> Retorna **-1**.
   - `Cruce(0,0,1)` -> Retorna **1**.
   - **Gana: 2**.
3. **Hijo Derecho**: `Caso Base(2)` -> Retorna **3**.
4. **Cruce Final**: Extensión Izq (1) + Extensión Der (3) = **4**.
5. **Veredicto**: `max(2, 3, 4)` = **4**.

---

## ⚖️ Batalla de los Algoritmos

| Paradigma | Algoritmo | Tiempo | Espacio | ¿Por qué DaC? |
| :--- | :--- | :--- | :--- | :--- |
| **Fuerza Bruta** | Bucles anidados | $O(n^2)$ | $O(1)$ | Demasiado lento para $10^5$. |
| **Programación Dinámica** | Kadane | $O(n)$ | $O(1)$ | Muy eficiente, pero no usa recursividad. |
| **Divide y Vencerás** | **Propuesto** | **$O(n \log n)$** | **$O(\log n)$** | **Estructural/Recursivo (Requerido).** |

---

## 🚀 Verificación y Escalabilidad

| Caso | Entrada | Esperado | Obtenido | Estatus |
| :--- | :--- | :--- | :--- | :--- |
| 1 | `[-2, 1, -3, 4, -1, 2, 1, -5, 4]` | 6 | 6 | ✅ |
| 2 | `[-1, -2, -3, -4]` | -1 | -1 | ✅ |
| 3 | `[5, 4, -1, 7, 8]` | 23 | 23 | ✅ |

### 🚀 Rendimiento Real en Rust
Basado en las ejecuciones locales para validar la escalabilidad:

| Elementos (N) | Suma Máxima | Tiempo de Ejecución |
| :--- | :--- | :--- |
| **10** | 11,002 | 0.0020 ms |
| **100** | 40,051 | 0.0143 ms |
| **1,000** | 219,422 | 0.2084 ms |
| **10,000** | 800,607 | 2.3423 ms |

### 🛰️ Rendimiento Real en Python (Google Colab)
Resultados obtenidos en el entorno de nube para la misma escala de datos:

| Elementos (N) | Suma Máxima | Tiempo de Ejecución |
| :--- | :--- | :--- |
| **10** | 9,580 | 0.03 ms |
| **100** | 50,931 | 0.29 ms |
| **1,000** | 225,297 | 3.69 ms |
| **10,000** | 468,549 | 45.86 ms |

---

## ⚖️ Análisis de Desempeño: Rust vs Python

Al observar los datos, surge una clara distinción en la eficiencia de ejecución entre ambos lenguajes.

> [!TIP]
> **¿Por qué la diferencia de tiempos?**
> Rust es un lenguaje compilado que gestiona la memoria y las llamadas a funciones a nivel de hardware, lo que lo hace ~20 veces más rápido que Python en procesos recursivos. Python, al ser un lenguaje interpretado con mayor "overhead" en la pila de llamadas, muestra tiempos más elevados pero mantiene una legibilidad superior.

> [!NOTE]
> **Eficiencia del Algoritmo**: A pesar de la diferencia de velocidad entre lenguajes, el algoritmo **Divide y Vencerás** demuestra su poder al mantener un crecimiento de tiempo sub-lineal, permitiendo que incluso en Python, procesar 10,000 elementos tome apenas una fracción de segundo.

---

## 🐍 Dualidad de Implementación

- **Rust (Velocidad)**: Forjado para el alto rendimiento y seguridad. [Ver main.rs](file:///c:/Users/kaleb/max_subarreglo/src/main.rs).
- **Python (Claridad)**: Diseñado para la visualización y fácil acceso. [Ver Notebook](file:///c:/Users/kaleb/max_subarreglo/max_subarreglo_python.ipynb) o [Abrir en Colab](https://colab.research.google.com/drive/1-5MFqD9j9oEBQc3ciGR2wA88EOnYzFRZ?usp=sharing).

---

## 📸 Galería de Evidencias

La validación visual es el testimonio final de nuestra odisea. A continuación, se presentan las capturas que certifican la victoria sobre la complejidad en ambos ecosistemas.

| 🦀 Implementación en Rust (Local) | 🐍 Implementación en Python (Nube) |
| :---: | :---: |
| ![Captura de Rust](image-1.png) | ![Captura de Python](image.png) |
| *Compilación exitosa y validación de casos base en tiempo real.* | *Visualización interactiva y escalabilidad demostrada en Colab.* |

> [!TIP]
> **Observación Técnica**: Nótese la diferencia en los tiempos de respuesta mostrados en las capturas, lo que corrobora el análisis de desempeño realizado previamente en este reporte.

## 🔗 Repositorio
👉 [GitHub: ADA_P3](https://github.com/TU_USUARIO/ADA_P3)

## 📄 Licencia
Distribuido bajo la Licencia **MIT**.
