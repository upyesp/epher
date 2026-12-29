# Guía de usuario de epher

¡Bienvenido! epher es una calculadora programable y con scripts. El lenguaje
que ejecuta también se llama epher, y es el mismo en todas partes: en la
calculadora, en la línea de comandos, en tu editor de código y dentro de una
nota markdown. Puedes usarla para un cálculo rápido o para construir tus
propias funciones y pequeños programas, y todo está disponible en ocho
idiomas.

Esta guía es para principiantes absolutos. Empieza con el cálculo más simple
posible y llega hasta todo el poder del lenguaje. Cada ejemplo muestra lo que
escribes y lo que epher responde.

Hay seis formas de usar epher. Elige la que más te convenga:

| Versión | Qué es | Cuándo conviene |
|---|---|---|
| **Línea de comandos** (CLI) | Comandos de texto en una terminal | Vives en la terminal y te gustan los scripts |
| **REPL** | Una sesión interactiva de `epher` en el indicador `epher>` | Quieres ida y vuelta rápida sin salir de la terminal |
| **Interfaz de terminal** (TUI) | Un programa a pantalla completa dentro de la terminal | Quieres una app de terminal con gráficos e historial |
| **Aplicación de escritorio** | Un programa normal con su propia ventana | Quieres una aplicación de escritorio |
| **Aplicación web** (PWA) | Se ejecuta en tu navegador, se puede instalar y funciona sin conexión | Quieres empezar rápido; sin instalación |
| **Editor** | La extensión de epher en tu editor de código o aplicación de notas: el lenguaje, en vivo mientras escribes | Escribes scripts como archivos, o guardas cálculos en notas markdown |

La aplicación de escritorio, la línea de comandos, el REPL y la interfaz de
terminal son un solo programa: una única descarga instala el comando
`epher`, que hace las cuatro cosas. La aplicación web es la excepción: no
necesita descarga. El editor es la otra excepción: la extensión de epher trae
su propia copia del lenguaje, así que no necesitas instalar la calculadora.

Las seis versiones entienden exactamente el mismo lenguaje. Apréndelo una
vez, úsalo en cualquier parte.

## 1. El lenguaje de epher

Este capítulo enseña el lenguaje compartido por todas las versiones de epher.
En la aplicación web o de escritorio, escribe una expresión y pulsa
**Intro** (o haz clic en el botón **=**). En la CLI, inicia la sesión con
`epher repl` y escribe después del prompt `epher>`. En la TUI (`epher tui`),
solo escribe y pulsa **Intro**. En la CLI también
puedes escribir `epher "expresión"` para evaluar una expresión directamente. En
un editor, escríbelo en un archivo `.epher` y la respuesta aparece junto a la
línea (capítulo 6).

### 1.1 Tu primer cálculo

Escribe esto:

```epher
2 + 3 * 4
```

epher responde:

```text
14
```

La multiplicación se hace antes que la suma, exactamente como en
matemáticas. Esa regla se llama *precedencia de operadores*.

### 1.2 Orden de las operaciones

El orden completo de precedencia, de más fuerte a más débil:

1. `!` factorial y `%` porcentaje (ambos posfijos)
2. `^` potencia
3. `*` y `/` multiplicación y división
4. `+` y `-` suma y resta

Usa paréntesis para cambiar el orden:

```epher
(2 + 3) * 4
```

```text
20
```

El operador `^` calcula potencias y funciona de derecha a izquierda:

```epher
2 ^ 10
```

```text
1024
```

```epher
2 ^ 3 ^ 2
```

```text
512
```

(`2 ^ 3 ^ 2` significa `2 ^ (3 ^ 2)`, es decir `2 ^ 9` = 512.)

Las potencias pueden ser fraccionarias. `2 ^ 0.5` es la raíz cuadrada de 2:

```epher
2 ^ 0.5
```

```text
1.41421356237
```

La resta y la división funcionan de izquierda a derecha:

```epher
10 - 3 - 2
```

```text
5
```

El signo `%` es un operador posfijo que significa «dividido entre 100»: `5%` es 0.05. Nunca mira los operadores que tiene alrededor, así que `200 + 10%` es 200.1. Para aumentar 200 un 10%, escribe la multiplicación:

```epher
200 * (1 + 10%)
```

```text
220
```


### 1.3 Los números especiales pi, e, tau y phi

Las constantes famosas están integradas:

```epher
pi
```

```text
3.14159265359
```

```epher
2 * pi
```

```text
6.28318530718
```

```epher
e
```

```text
2.71828182846
```

Dos más: `tau` es una vuelta completa (2 pi) y `phi` es el número áureo:

```epher
tau
```

```text
6.28318530718
```

```epher
phi
```

```text
1.61803398875
```

### 1.4 Comparar y lógica

Puedes comparar números. El resultado es `true` (verdadero) o `false`
(falso):

| Comparación | Significado |
|---|---|
| `a > b` | a es mayor que b |
| `a < b` | a es menor que b |
| `a >= b` | a es mayor o igual que b |
| `a <= b` | a es menor o igual que b |
| `a == b` | a es igual a b (nota el doble `=`) |
| `a != b` | a no es igual a b |

```epher
3 > 2
```

```text
true
```

```epher
1 != 2
```

```text
true
```

Combina comparaciones con `and`, `or` y `not`:

```epher
3 > 2 and 2 < 3
```

```text
true
```

```epher
not 3 > 2
```

```text
false
```

### 1.5 Variables

Dale un nombre a un valor con un solo `=`:

```epher
x = 5
```

```text
5
```

epher te repite el valor. Desde ahora, `x` se puede usar en cualquier parte:

```epher
x ^ 2
```

```text
25
```

Puedes cambiar una variable cuando quieras. Conserva su valor hasta que la
cambies:

```epher
x = x + 1
```

```text
6
```

> Los nombres pueden contener letras y guiones bajos, como `radius` o
> `my_total`. No pueden contener espacios ni empezar por un número.

Tres nombres están reservados: `i`, `j` y `k`, la unidad imaginaria y las dos unidades cuaterniónicas (secciones 1.18 y 1.30).

La variable especial `ans` contiene siempre la respuesta anterior,
como la tecla `Ans` de una calculadora de bolsillo, útil para encadenar
cálculos:

```epher
2 + 3
ans * 2
```

```text
5
10
```

Una lista puede llenar varios nombres a la vez, `{a, b} = list` desarma
una lista de izquierda a derecha (la sección 1.11 muestra funciones que
devuelven así más de una respuesta):

```epher
{a, b} = {10, 20}; a + b
```

```text
{10, 20}
30
```

Una posición que no quieres se escribe `_`:

```epher
{x, _} = {7, 8}; x
```

```text
{7, 8}
7
```

### 1.6 Constantes: nombres que nunca cambian

Una *constante* es un nombre cuyo valor nunca cambia, como el `pi`
integrado, pero elegido por ti. Define una con `const`:

```epher
const tax = 0.2
```
Definir una constante no imprime nada: una constante es un ajuste, como un `def`, no una respuesta; la vinculación es real igualmente.

Úsala donde pueda ir un número:

```epher
100 * (1 + tax)
```

```text
120
```

El valor es fijo: cambiarlo con `=` es un error,

```epher
tax = 0.25
```

```text
error: cannot assign to constant tax
```

y redefinirla con un valor distinto también:

```epher
const tax = 0.25
```

```text
error: constant already defined: tax
```

Las constantes se diferencian de las variables en una cosa más: como `pi`,
funcionan dentro de tus propias funciones.

```epher
const g = 9.81
```

```epher
def weight(m) = m * g
```

```epher
weight(80)
```

```text
784.8
```

Guarda una constante para sesiones futuras con `save tax`, igual que una
función (capítulo 4.4).

> Una variable y una constante no pueden compartir nombre: tras
> `const tax = 0.2`, `tax = ...` siempre es un error. Elige otro nombre o
> empieza una sesión nueva.

### 1.7 Cadenas y print

Una cadena es texto entre comillas dobles: `"hello"`. Las cadenas se concatenan con `+`, se comparan con `==` y `!=`, se ordenan con `<` y `>` (orden de diccionario), se cuentan con `len` y se indexan desde 1 como las listas:

```epher
"hello" + " " + "world"
len("hello")
"hello"[1]
"abc" == "abd"
"apple" < "banana"
```

```text
hello world
5
h
false
true
```

Una barra invertida dentro de una cadena inicia una **secuencia de
escape**: `\n` es una línea nueva, `\t` una tabulación, y `\\` y `\"`
son la barra invertida y la comilla en sí, así una cadena puede
contener comillas dobles:

```epher
s = "say \"hi\""
len("a\nb")
```

```text
say "hi"
3
```

**str(x)** escribe un valor como lo haría el panel de respuestas, y
**print(a, b, …)** une sus argumentos con espacios en una línea:

```epher
print("x =", 42)
```

```text
x = 42
```

Una pequeña biblioteca cubre el resto de la escritura de informes.
**upper** y **lower** cambian la caja, **trim** recorta los espacios de
los extremos, **substr** toma un trozo (desde 1, como cualquier
índice), **find** informa dónde aparece un texto (0 cuando no está),
**replace** cambia cada copia de un texto por otra, **split** rompe un
texto en una lista en un separador, **join** pega una lista en un solo
texto, y **fixed** escribe un número con exactamente los decimales que
pidas, el cero que un informe quiere, conservado:

```epher
upper("hello")
substr("2026-09-17", 1, 4)
find("hello world", "world")
replace("2026-09-17", "-", "/")
split("a,b,c", ",")
join({1, 2, 3}, "-")
fixed(3.1, 2)
```

```text
HELLO
2026
7
2026/09/17
{a, b, c}
1-2-3
3.10
```

### 1.8 Decisiones con if

`if` elige entre dos valores:

```epher
if 3 > 2 then 10 else 20
```

```text
10
```

La forma es siempre `if condición then valor_si_verdadero
else valor_si_falso`. La parte `else` es obligatoria.

Un ejemplo más útil con una variable:

```epher
price = 100
if price > 50 then 2 else 1
```

```text
100
2
```

> Un `if` también puede comparar cadenas (sección 1.7): ambas ramas solo
> necesitan ser valores del mismo tipo: números con números, cadenas con
> cadenas.

### 1.9 Bucles con while

`while` repite una instrucción mientras se cumpla una condición:

```epher
x = 0; while x < 5 do x = x + 1; x
```

```text
0
5
```

Lee ese script así: *empieza x en 0; mientras x sea menor que 5, suma 1 a x;
luego muestra x.* El resultado es 5 porque el bucle se ejecutó cinco veces.

> **Red de seguridad:** epher detiene cualquier bucle después de 100 000
> pasos y muestra `error: step limit exceeded`. Eso te protege de bucles que
> nunca terminarían. Si lo ves, tu condición probablemente nunca se volvió
> falsa.

Un bucle también se puede dejar a propósito: la sección siguiente añade
`break` y `continue`, y una función añade `return` (sección 1.11).

### 1.10 Bucles con for

`for` repite una sentencia una vez por valor y reúne los valores del cuerpo en una lista: sobre un rango `start to end` (inclusive) con un `step` opcional, o sobre los elementos de una lista:

```epher
for k in 1 to 5 do k^2
for x in {2, 3, 4} do 10*x
for k in 0 to 1 step 0.5 do k
```

```text
{1, 4, 9, 16, 25}
{20, 30, 40}
{0, 0.5, 1}
```

La variable del bucle tiene ámbito de bucle: después, el nombre vuelve a significar lo que significaba antes, mientras que las asignaciones a otros nombres dentro del cuerpo persisten. Con print, un bucle escribe líneas legibles:

```epher
for k in 1 to 3 do print("line", k)
```

```text
{line 1, line 2, line 3}
```

La misma red de seguridad de 100.000 pasos limita un bucle for que un while.

**Salir de un bucle antes de tiempo.** `break` detiene el bucle en el
acto; los valores recogidos hasta ahí son la respuesta del bucle.
`continue` se salta el resto de la pasada y pasa al valor siguiente.
Ambos son sentencias, así que van detrás de un `if`:

```epher
for k in 1 to 6 do if mod(k, 2) == 1 then k
for k in 1 to 10 do if k == 4 then break else k
total = 0
for k in 1 to 6 do if mod(k, 2) == 0 then continue else total = total + k
total
```

```text
{1, 3, 5}
{1, 2, 3}
0
{1, 4, 9}
9
```

El del medio se lee así: para k de 1 a 10, si k es 4 para; si no,
devuelve k. La respuesta del bucle son los valores que vio antes de
parar. El último par muestra `continue` contando: la lista recogida de
la línea for es la suma acumulada - 1, luego 4, luego 9 - y las pasadas
pares se saltaron, así que no aportaron nada. El `total` final, 9, es
la suma de los valores impares. Un `if` sin `else` no aporta nada
cuando su condición es falsa: así el primer bucle conserva solo los
impares, y así un bucle puede *filtrar* una lista además de
transformarla.


### 1.11 Tus propias funciones con def

Una función es un cálculo con nombre y parámetros:

```epher
def f(x) = x ^ 2
```

Luego úsala:

```epher
f(7)
```

```text
49
```

Las funciones pueden tener varios parámetros:

```epher
def area(w, h) = w * h
area(3, 4)
```

```text
12
```

También puedes definir una función sin parámetros:

```epher
def answer() = 42
answer()
```

```text
42
```

**Un cuerpo con varios pasos.** Cuando una expresión no basta, dale a
la función un cuerpo `do … end`. Las sentencias se ejecutan una tras
otra en orden, y el valor de la última es la respuesta:

```epher
def hyp(a, b) do
  c = a ^ 2 + b ^ 2
  sqrt(c)
end
hyp(3, 4)
```

```text
5
```

El nombre intermedio `c` vive dentro de la llamada; no es visible desde
fuera, y dos llamadas no ven el `c` de la otra.

**return: respuesta ahora.** `return value` responde de inmediato y se
salta el resto del cuerpo, la forma natural para una elección con
salida anticipada:

```epher
def grade(s) do
  if s >= 90 then return "A"
  if s >= 80 then return "B"
  "C"
end
grade(95); grade(85); grade(40)
```

```text
A
B
C
```

`return` también abandona un bucle que busca, en el momento en que
encuentra:

```epher
def firstsq(xs) do
  for x in xs do
    if x ^ 0.5 == floor(x ^ 0.5) then return x
  0
end
firstsq({3, 5, 9, 11}); firstsq({3, 5, 7})
```

```text
9
0
```

Una regla mantiene los bloques legibles: el `end` siempre cierra el do
de la función, un `if`, un `for` o un `while` no lleva `end`. Un
cuerpo que termina sin respuesta (digamos, que todos los caminos
devolvieron nada) es un error, no un silencio: epher lo dice y nombra
la función.

> **¿Más de una respuesta?** Devuelve una lista, y ponle nombre de un
> solo golpe con la desestructuración de la sección 1.5:
> `{mean, sd} = {4, 1.6}`.

### 1.12 Recursión: una función que se llama a sí misma

El ejemplo más famoso son los números de Fibonacci:

```epher
def fib(n) = if n <= 1 then n else fib(n - 1) + fib(n - 2)
```

```epher
fib(10)
```

```text
55
```

`fib(10)` es el décimo número de Fibonacci. La función se llama a sí misma
con argumentos más pequeños hasta llegar a `n <= 1`. Esto funciona porque la
forma `if ... then ... else ...` solo calcula la rama que necesita.

> El cuerpo de una función es una expresión tras el `=`, o un bloque
> `do … end` de varias sentencias con `return` para salidas anticipadas
> (sección 1.11). Combina varios cálculos en un script en su lugar
> (sección siguiente) cuando no hace falta una función.

### 1.13 Scripts: varias instrucciones a la vez

Un *script* es varias instrucciones unidas con `;` o con saltos de
línea, que significan exactamente lo mismo, ejecutadas una tras otra:

```epher
x = 10; y = x + 5; x + y
```

```text
10
15
25
```

Los scripts son la forma de construir pequeños programas: prepara
variables, haz bucles y muestra un resultado final.

Un script también es **autocontenido**: las constantes y funciones que
define son suyas, y se olvidan cuando el script termina; sus variables
y `ans` permanecen. Eso es lo que te permite ejecutar ejemplo tras
ejemplo: un script que empieza con `const tax = 0.25` se ejecuta igual
la décima vez que la primera, sin importar lo que definieran los
scripts anteriores. Si quieres que una constante o una función del
script permanezca en la sesión, termina con `share`:

```epher
const tax = 0.2
total = 100 * (1 + tax)
share tax        # the session keeps tax; total stays with the script
```

Los saltos de línea y `;` son el mismo separador, y puedes mezclarlos
libremente. El botón **Copiar** situado encima de cada ejemplo de varias
líneas copia el script completo, y puedes pegarlo directamente en epher: el
campo de entrada de la aplicación web y de la aplicación de escritorio, la
interfaz de terminal y `epher repl` ejecutan todas las líneas en orden,
exactamente como si las hubieras escrito una a una. Unir varias
instrucciones con `;` en una línea funciona en todas partes también,
incluida la línea de comandos de un solo uso (sección 4.1).

Un script también puede vivir en un archivo con el tipo de archivo `.epher`:
la extensión del editor lo ejecuta en vivo, con cada respuesta junto a su línea
(capítulo 6), y la línea de comandos lo ejecuta por su nombre (sección 4.2).


Los scripts pueden llevar **comentarios**: notas para ti que epher se salta, escritos al estilo PHP. `//` o `#` comentan hasta el final de la línea, y `/* ... */` comenta un bloque. Una nota sobre una instrucción va al final de esta, tras `//`, nunca dentro de la instrucción:

```epher
// a small script with notes
r = 3 # radius in metres
area = pi * r ^ 2 // pi r squared
area
```

A block comment may also span several lines. A script file or a pasted
program arrives as one whole program, so its block comments may span
lines:

```epher
/* the area of a circle
of radius 3 */
pi * 3 ^ 2
```

Input that arrives line by line - typing into the REPL or the terminal
UI, or a piped script - takes one line at a time, so there a block
comment opens and closes on the same line.
### 1.14 Resultados exactos: frac, dec y big

Normalmente epher calcula con números decimales como una
calculadora de bolsillo, y los resultados se redondean a doce cifras
significativas como los muestra una calculadora: `0.1 + 0.2` es
`0.3`, nunca `0.30000000000000004`. Las fracciones exactas están
activadas por defecto, un resultado con una buena fracción de
denominador pequeño cuyo decimal se repite se muestra como tal.
`1 / 3` se muestra como `1/3` sin pedirlo:

```epher
1 / 3
```

```text
1/3
```

Con **fracciones exactas desactivadas** en los ajustes de resultados
(capítulo 2.2), la misma división muestra `0.333333333333`.
**frac(n, d)** crea una fracción exacta que se mantiene exacta a través
de los cálculos:

```epher
frac(1, 3)
```

```text
1/3
```

Las fracciones se mantienen exactas a través de los cálculos:

```epher
frac(1, 3) * 3
```

```text
1
```

**dec(x)** crea un decimal exacto. `0.1 + 0.2` muestra `0.3` en ambos
casos, la diferencia es aritmética:

```epher
0.1 * 3 - 0.3
dec(0.1) * 3 - dec(0.3)
```

```text
0.0000000000000000555111512313
0.0
```

El resultado flotante lleva el pequeño error de redondeo que toda
computadora comete con los decimales; `dec()` mantiene la aritmética
exacta.

**big(x)** crea un número entero exacto, para valores demasiado grandes para
una calculadora de bolsillo:

```epher
big(10 ^ 20)
```

```text
100000000000000000000
```

**Bases numéricas** escriben los enteros como los escribe la comunidad
matemática: `0b` para binario, `0o` para octal, `0x` para hexadecimal
(el prefijo cambia la escritura, nunca el valor):

```epher
0b1010 + 0xFF
```

```text
265
```

Para volver, **bin(x)**, **oct(x)** y **hex(x)** devuelven la escritura
con prefijo de un número entero, lista para usarse de nuevo:

```epher
hex(255)
bin(10)
```

```text
0xff
0b1010
```

**exact(x)** reconstruye la fracción exacta detrás de un resultado decimal: cualquier valor con una buena fracción de denominador pequeño se muestra así. Es la misma reconstrucción que las aplicaciones usan por defecto, por eso `1 / 3` normalmente se muestra como `1/3`:

```epher
exact(0.3333333333333333)
exact(0.30000000000000004)
```

```text
1/3
3/10
```

Un valor irracional como `pi` no tiene una buena fracción, así que `exact()` lo deja igual.

Los verbos de formato escriben un número en otra notación. **scientific(x)** usa una cifra antes del exponente, **engineering(x)** exponentes en pasos de tres (la mantisa queda entre 1 y 1000), y **grouped(x)** inserta espacios finos como separadores de miles:

```epher
scientific(12345)
engineering(12345)
engineering(0.5)
grouped(1234567.89)
```

```text
1.2345e4
12.345e3
500e-3
1 234 567.89
```

La aplicación web y la TUI también ofrecen estas opciones de visualización (capítulos 2.2 y 5.2): fracciones exactas activadas o desactivadas, notación Auto/científica/de ingeniería y separadores de miles. Los ajustes solo cambian cómo se muestran los resultados; los valores siguen siendo números decimales normales.

### 1.15 Funciones integradas

epher tiene las funciones de una calculadora científica, agrupadas por familia.

La trigonometría trabaja en radianes. Usa `deg` y `rad` para convertir:

| Función | Significado | Ejemplo | Resultado |
|---|---|---|---|
| `sin(x)`, `cos(x)`, `tan(x)` | funciones trigonométricas | `sin(pi / 2)` | `1` |
| `asin(x)`, `acos(x)`, `atan(x)` | trigonometría inversa | `atan(1)` | `0.7853981633974483` |
| `atan2(y, x)` | ángulo del punto (x, y) | `atan2(1, 1)` | `0.7853981633974483` |
| `deg(x)` | radianes → grados | `deg(pi)` | `180` |
| `rad(x)` | grados → radianes | `rad(180)` | `3.14159265359` |
| `sinh(x)`, `cosh(x)`, `tanh(x)` | funciones hiperbólicas | `sinh(1)` | `1.1752011936438014` |
| `asinh(x)`, `acosh(x)`, `atanh(x)` | hiperbólicas inversas | `acosh(1)` | `0` |

Potencias, raíces y logaritmos (en una calculadora `log` es base 10):

| Función | Significado | Ejemplo | Resultado |
|---|---|---|---|
| `sqrt(x)` | raíz cuadrada | `sqrt(16)` | `4` |
| `cbrt(x)` | raíz cúbica | `cbrt(-27)` | `-3` |
| `root(n, x)` | raíz n-ésima | `root(3, 8)` | `2` |
| `exp(x)` | e elevado a x | `exp(1)` | `2.71828182846` |
| `ln(x)` | logaritmo natural | `ln(e)` | `1` |
| `log(x)` | logaritmo base 10 | `log(100)` | `2` |
| `log2(x)` | logaritmo base 2 | `log2(8)` | `3` |
| `logb(b, x)` | logaritmo en base b | `logb(2, 8)` | `3` |
| `hypot(a, b)` | hipotenusa | `hypot(3, 4)` | `5` |
| `5!` (también `fact(n)`) | factorial | `5!` | `120` |

Redondeo, signos y números enteros:

| Función | Significado | Ejemplo | Resultado |
|---|---|---|---|
| `abs(x)` | valor absoluto | `abs(-3)` | `3` |
| `floor(x)` / `ceil(x)` | redondear abajo / arriba | `floor(2.7)` | `2` |
| `round(x)` | el más cercano, medio siempre lejos de cero | `round(2.5)` | `3` |
| `trunc(x)` | quitar la parte decimal | `trunc(-2.9)` | `-2` |
| `sign(x)` | -1, 0 o 1 | `sign(-5)` | `-1` |
| `ncr(n, r)` | combinaciones | `ncr(52, 5)` | `2598960` |
| `npr(n, r)` | permutaciones | `npr(5, 2)` | `20` |
| `gcd(a, b)` / `lcm(a, b)` | divisores y múltiplos comunes | `gcd(12, 18)` | `6` |
| `mod(a, b)` | resto | `mod(7, 3)` | `1` |

Los primos y los divisores trabajan con números enteros:

| Función | Significado | Ejemplo | Resultado |
|---|---|---|---|
| `isprime(n)` | verdadero cuando n es primo | `isprime(97)` | `true` |
| `nextprime(n)` / `prevprime(n)` | los primos más cercanos | `nextprime(10)` | `11` |
| `factors(n)` | factorización en primos | `factors(360)` | `2^3 * 3^2 * 5` |
| `totient(n)` | phi de Euler | `totient(12)` | `4` |
| `ndivisors(n)` | cuántos divisores tiene | `ndivisors(360)` | `24` |
| `modpow(b, e, m)` | b elevado a e, módulo m, exacto | `modpow(2, 10, 1000)` | `24` |


La estadística acepta cualquier número de argumentos:

| Función | Significado | Ejemplo | Resultado |
|---|---|---|---|
| `sum(...)` / `product(...)` | totales | `sum(1, 2, 3)` | `6` |
| `mean(...)` | promedio | `mean(1, 2, 3)` | `2` |
| `median(...)` | valor central | `median(1, 2, 3, 4)` | `2.5` |
| `min(...)` / `max(...)` | el menor / el mayor | `max(4, 1, 3)` | `4` |
| `variance(...)` / `stdev(...)` | dispersión de los valores | `stdev(2, 4)` | `1` |

Las capas exactas de la sección 1.14 se mantienen:

| Función | Significado | Ejemplo | Resultado |
|---|---|---|---|
| `frac(n, d)` | fracción exacta | `frac(1, 3)` | `1/3` |
| `dec(x)` | decimal exacto | `dec(0.1)` | `0.1` |
| `big(x)` | número entero exacto | `big(10 ^ 20)` | `100000000000000000000` |
| Binario, octal, hex | `0b…`, `0o…`, `0x…` | `0xFF + 0b1` |
| Escritura en base | `bin(x)`, `oct(x)`, `hex(x)` | `hex(255)` |
| Primos | `isprime(n)`, `factors(n)`, … | `factors(360)` |
| `bin(x)` / `oct(x)` / `hex(x)` | escritura con prefijo en base 2 / 8 / 16 | `hex(255)` | `0xff` |

Se combinan como todo lo demás:

```epher
min(sqrt(16), 5)
```

```text
4
```

Las constantes físicas usan unidades del SI, como las astronómicas de la sección 1.29:

| Nombre | Significado | Valor |
|---|---|---|
| `G` | constante gravitacional de Newton | 6.6743e-11 |
| `gamma` | constante de Euler-Mascheroni | 0.577215664902 |
| `q_e` | carga elemental | 1.602176634e-19 |
| `ev` | electronvoltio, en julios | 1.602176634e-19 |
| `eps_0` | permitividad del vacío | 8.8541878128e-12 |
| `mu_0` | permeabilidad del vacío | 1.25663706212e-6 |
| `z_0` | impedancia del vacío | 376.730313668 |
| `m_e` | masa del electrón | 9.1093837139e-31 |
| `m_p` | masa del protón | 1.67262192595e-27 |
| `m_n` | masa del neutrón | 1.67492750056e-27 |
| `m_u` | unidad de masa atómica | 1.66053906892e-27 |
| `a_0` | radio de Bohr | 5.29177210544e-11 |
| `alpha` | constante de estructura fina | 0.0072973525643 |
| `r_inf` | constante de Rydberg | 10973731.568160 |
| `mu_b` | magnetrón de Bohr | 9.2740100783e-24 |
| `n_a` | constante de Avogadro | 6.02214076e23 |
| `faraday` | constante de Faraday, C/mol | 96485.33212 |
| `r_gas` | constante molar de los gases | 8.31446261815 |
| `atm` | atmósfera estándar, en pascales | 101325 |
| `wien` | constante de longitud de onda de Wien | 0.002897771955 |
| `phi_0` | cuanto de flujo magnético | 2.067833848e-15 |
| `m_P` | Planck-Masse | 2.176434e-8 |
| `l_P` | Planck-Länge | 1.616255e-35 |
| `t_P` | Planck-Zeit | 5.391247e-44 |
| `r_e` | klassischer Elektronenradius | 2.8179403205e-15 |
| `lambda_c` | Compton-Wellenlänge | 2.42631023867e-12 |
| `mu_n` | Kernmagneton | 5.050783699e-27 |


### 1.16 Leer los errores

Cuando algo sale mal, epher te lo dice en lugar de adivinar:

```epher
1 / 0
```

```text
error: division by zero
```

```epher
sqrt(-4)
```

```text
2i
```

```epher
unknown_name
```

```text
error: unknown name: unknown_name
```

```epher
foo(1)
```

```text
error: unknown name: foo
```

El último ejemplo es importante: epher te dice exactamente qué nombre no
conoce, para que puedas arreglar tu expresión.

### 1.17 Referencia rápida

| Qué | Sintaxis | Ejemplo |
|---|---|---|
| Sumar, restar, multiplicar, dividir | `+ - * /` | `7 / 2` |
| Potencia | `^` (de derecha a izquierda) | `2 ^ 10` |
| Factorial | `!` (postfijo) | `5!` |
| Porcentaje | `%` (posfijo) | `200 * (1 + 10%)` |
| Paréntesis | `( )` | `(2 + 3) * 4` |
| Constantes | `pi`, `e`, `tau`, `phi` | `2 * pi` |
| Notación científica | `2.5e-3` | `6.02e23` |
| Comparar | `> < >= <= == !=` | `3 >= 2` |
| Lógica | `and or not` | `a > 1 and a < 10` |
| Variable | `name = value` | `x = 5` |
| Constante | `const name = value` | `const tax = 0.2` |
| Decisión | `if c then a else b` | `if x > 0 then 1 else -1` |
| Elegir sentencias | `if c then sentencia [else sentencia]` | `if k == 4 then break` |
| Bucle | `while c do statement` | `while x < 5 do x = x + 1` |
| Bucle for | `for k in a to b step s do sentencia` | `for k in 1 to 5 do k^2` |
| Salir / saltar un bucle | `break`, `continue` | `if k == 4 then break` |
| Función | `def name(params) = expr` o `do … end` | `def f(x) = x ^ 2` |
| Respuesta ahora | `return value` | `if ok then return x` |
| Varios nombres | `{a, b} = list` (`_` se salta) | `{m, sd} = stats(d)` |
| Cadenas | `"..."`, `+` une, `s[k]`, `==`, `<` | `"a" + "b"` |
| Biblioteca de cadenas | `upper` `lower` `trim` `substr` `split` `join` `find` `replace` `fixed` | `split("a,b", ",")` |
| Print | `print(a, b, ...)` | `print("x =", 42)` |
| Script | instrucciones unidas con `;` o saltos de línea | `x = 1; x + 1` |
| Fracción exacta | `frac(n, d)` | `frac(1, 3)` |
| Decimal exacto | `dec(x)` | `dec(0.1) + dec(0.2)` |
| Número entero exacto | `big(x)` | `big(10 ^ 20)` |
| Reconstruir una fracción | `exact(x)` | `exact(0.3333333333333333)` |
| Científica, ingeniería, agrupada | `scientific(x)` `engineering(x)` `grouped(x)` | `engineering(12345)` |
| Unidad imaginaria | `i`, o un literal `4i` | `sqrt(-1)` |
| Partes de un complejo | `re(z)` `im(z)` `arg(z)` `conj(z)` `abs(z)` | `re(3 + 4i)` |
| Resolver una ecuación | `solve lhs == rhs` | `solve x^2 == 9` |
| Derivada numérica | `derivative(expr, x)` | `derivative(x^2, 3)` |
| Integral definida | `integral(expr, a, b)` | `integral(x^2, 0, 3)` |
| Binario, octal, hex | `0b…`, `0o…`, `0x…` | `0xFF + 0b1` |
| Escritura en base | `bin(x)`, `oct(x)`, `hex(x)` | `hex(255)` |
| Primos | `isprime(n)`, `factors(n)`, … | `factors(360)` |
| Literal de lista | `{…}` | `{1, 2, 3}` |
| Elemento de lista | `list[k]` (base 1) | `{5, 6}[2]` |
| Estadística de lista | `mean(lista)`, `median(lista)`, … | `stdev(d)` |
| Forma de lista | `len(s)`, `sort(s)`, `mode(s)`, `range(s)`, `quartile(s, k)` | `quartile(d, 1)` |
| Regresión lineal | `linreg(xs, ys)` | `linreg(x, y)` |
| Familia de regresiones | `quadreg` `expreg` `powreg` `logreg` | `quadreg(xs, ys)` |
| Familia normal | `normpdf` `normcdf` `invnorm` | `invnorm(0.975)` |
| Familia t | `tpdf` `tcdf` `invt` | `invt(0.975, 10)` |
| Familia chi-cuadrado | `chi2pdf` `chi2cdf` `invchi2` | `chi2cdf(3.84, 1)` |
| Familias discretas | `binompdf` `binomcdf` `poissonpdf` `poissoncdf` | `binomcdf(2, 10, 0.5)` |
| Pruebas e intervalos | `ztest` `ttest` `zinterval` `tinterval` `chisq_gof` | `tinterval(d, 0.95)` |
| ANOVA y t emparejada | `anova(listas...)`, `ttestpaired(a, b)` | `anova(g1, g2, g3)` |
| Gráficos de datos | `graph scatter(xs, ys)` `histogram(data)` `boxplot(data)` | `graph boxplot(d)` |
| Números aleatorios | `random()`, `random(a, b)`, `randint(a, b)`, `randseed(n)` | `randint(1, 6)` |
| Extracciones normales | `randn(mu, sigma)` | `randn(0, 1)` |
| Explorador de constantes | Ayuda → Constantes: todas las constantes, agrupadas | Ayuda → Constantes |
| Cantidad | `5 m`, `60 mile/hr`, `1 km` | `2 m^2` |
| Convertir | `expr in unidad` o `expr -> unidad` | `72 km/hr in m/s` |
| Prefijos | `k M G T m µ n p` escalan cualquier unidad | `5 km`, `3 MPa`, `1 GHz` |
| Y, O bit a bit | `a & b`, `a \| b` | `0xFF & 0x0F` |
| O exclusivo bit a bit | `a xor b` | `5 xor 3` |
| No bit a bit | `~a` | `~0` |
| Desplazamientos | `a << n`, `a >> n` | `1 << 8` |
| Tamaño de palabra | `bits(n)` para 8, 16, 32, 64 | `bits(8)` |
| Relación implícita | `graph lhs == rhs` | `graph x^2 + y^2 == 1` |
| Literal de matriz | `[[1, 2], [3, 4]]` | `[[1, 2], [3, 4]] * [[5, 6], [7, 8]]` |
| Funciones matriciales | `det` `inv` `transpose` `trace` `dim` `ref` `rref` | `rref([[2, 1, 5], [1, -1, 1]])` |
| Solucionador TVM | `tvm_n` `tvm_i` `tvm_pv` `tvm_pmt` `tvm_fv` | `tvm_pmt(360, 0.08/12, -100000, 0)` |
| VAN y TIR | `npv(rate, flows)` `irr(flows)` | `irr({-100, 60, 60})` |
| Amortización | `amort(p, r, n, k)` | `amort(1000, 0.01, 12, 6)` |
| Interés | `simple_interest` `compound_interest` | `compound_interest(1000, 0.05, 2)` |

### 1.18 Números complejos

epher calcula con números complejos automáticamente. La unidad imaginaria es **i**, igual que `pi`:

```epher
i ^ 2
sqrt(-1)
```

```text
-1
i
```

A diferencia de cualquier otro nombre integrado, `i` no puede reutilizarse: `i = 5` se rechaza, así que la unidad imaginaria nunca puede quedar oculta - ni por una asignación, ni por una sesión antigua guardada. `j` y `k`, las otras dos unidades cuaterniónicas (sección 1.30), siguen la misma regla.

Escribe un número complejo con el sufijo `i`, sin signo de multiplicación: `3 + 4i` es un literal, `2.5i` funciona, y también los literales con base (`0xFFi`). La aritmética habitual se extiende: sumar, restar, multiplicar, dividir y potencias funcionan, e `i` sigue la precedencia normal (`i ^ 2` se agrupa como cualquier potencia).

Las funciones reales también se extienden. Con un argumento complejo calculan en el plano complejo; con un argumento real fuera de su dominio real devuelven el resultado complejo principal en lugar de un error:

```epher
ln(-1)
asin(2)
exp(i * pi)
```

```text
3.14159265359i
1.57079632679-1.31695789692i
-1+0.000000000000000122464679915i
```

(`exp(i * pi)` es exactamente `-1`; los últimos dígitos son el ruido de `sin(pi)` en la aritmética de la máquina.)

Cuatro funciones leen las partes de un número complejo, y `abs()` es su módulo:

```epher
re(3 + 4i)
im(3 + 4i)
arg(-1)
conj(3 - 4i)
abs(3 + 4i)
```

```text
3
4
3.14159265359
3+4i
5
```

Las funciones de enteros (`fact`, `gcd`, `floor`, `isprime`, ...) rechazan argumentos complejos con un error de tipo.

### 1.19 Resolver ecuaciones

**solve** encuentra las raíces de una ecuación con una variable. La ecuación usa `==`:

```epher
solve x^2 == 5*x + 6
```

```text
x = -1, x = 6
```

Las ecuaciones polinómicas (construidas con `+ - * ^` y constantes) dan todas las raíces, reales y complejas:

```epher
solve x^2 == -1
solve x^2 + 2*x + 5 == 0
solve (x - 1)^2 == 0
```

```text
x = -i, x = i
x = -1-2i, x = -1+2i
x = 1
```

La variable a resolver es `x` si aparece, si no la única otra variable. Las constantes y variables ligadas actúan como parámetros:

```epher
const kk = 3
solve kk*x == 12
```

```text
x = 4
```

Cualquier otra ecuación se explora numéricamente en -100..100: las raíces se encierran por cambios de signo, así que `solve sin(x) == 0.5` lista cada raíz del intervalo. Dos límites honestos: una raíz donde la función solo toca cero (como `x^2 == 0` por el camino numérico) puede perderse, y las ecuaciones con varias variables sin ligar son un error.

### 1.20 Cálculo: derivada e integral

**derivative(expr, p)** es la derivada numérica de `expr` en `p`. El primer argumento sigue siendo una expresión, y su variable libre es la que se deriva:

```epher
derivative(x^2, 3)
derivative(sin(t), 0)
```

```text
6
1
```

Como el argumento sigue siendo una expresión, la derivada se puede graficar: `graph derivative(x^3 - x, x)` dibuja la curva de pendientes.

**integral(expr, a, b)** es la integral definida de `a` a `b`, calculada con cuadratura adaptativa de Simpson:

```epher
integral(x^2, 0, 3)
integral(sin(x), 0, pi)
```

```text
9
2
```

`integral(x^2, 3, 0)` es `-9` (la integral con signo), y un límite superior graficable funciona: `graph integral(x^2, 0, x)`.

Ambos son numéricos; las expresiones deben tomar valores reales en el intervalo, y una expresión con varias variables es un error.

### 1.21 Datos: listas, estadística y regresión

Una lista es una columna de números entre llaves: `{1, 2, 3}`. Los
elementos son expresiones, la lista vacía `{}` está permitida, y una
lista se asigna a un nombre como cualquier valor:

```epher
d = {12, 15, 14, 16, 13, 15, 14, 17}
d[2]
len(d)
```

`list[k]` es el elemento k-ésimo, con base 1 como en una calculadora;
un índice fuera de la lista es un error. El corchete une más fuerte
que `^`, así que `d[2]^2` es `(d[2])^2`.

La aritmética sobre una lista es elemento a elemento, y un número solo
se aplica a cada elemento:

```epher
{1, 2, 3} * 2
{1, 2, 3} + 10
```

Dos listas deben tener la misma longitud para `+ - * / ^`. `==` y `!=`
comparan listas completas; las comparaciones de orden las rechazan.

Las funciones estadísticas aceptan una lista como único argumento (la
forma con varios argumentos se mantiene, `mean(1, 2, 3)` sigue
funcionando): `sum product mean median mode variance stdev min max
range`. Las nuevas funciones de forma son `len(lista)`, `sort(lista)`
(copia ascendente), `mode(lista)` (valor más frecuente, el menor en
caso de empate), `range(lista)` (mayor menos menor valor) y
`quartile(lista, k)` para k en 1..3 (cuartiles al estilo TI, mediana
de las mitades):

```epher
mean(d)
median(d)
quartile(d, 1)
```

**linreg(xs, ys)** ajusta la recta de mínimos cuadrados a dos listas
de la misma longitud y la informa con el coeficiente de correlación r:

```epher
linreg({1, 2, 3, 4}, {2.1, 4.2, 5.8, 8.1})
```

La recta ajustada es una presentación, como las raíces de solve; la
imagen del ajuste vive en el gráfico de dispersión (sección 1.23).

El resto de la familia de regresiones ajusta los modelos a los que crecen las calculadoras: **quadreg** ajusta `y = a*x^2 + b*x + c` (al menos 3 puntos), **expreg** ajusta `y = a*e^(b*x)` (y > 0), **powreg** ajusta `y = a*x^b` (x e y > 0), y **logreg** ajusta `y = a + b*ln(x)` (x > 0). Cada uno informa el modelo con su r:

```epher
quadreg({1, 2, 3, 4}, {1, 4.1, 8.9, 16.2})
expreg({1, 2, 3}, {2.7, 7.4, 20.1})
```

```text
y = 1.05*x^2 + -0.21*x + 0.2 (r = 0.9999)
y = 0.9911*e^(1.0037*x) (r = 1)
```

El r de un ajuste transformado es la correlación del par linealizado: el mismo número que informan TI y NumWorks. Cada modelo también puede dibujarse sobre un diagrama de dispersión: `graph scatter(xs, ys, quadreg)` (o expreg, powreg, logreg) traza los puntos con la curva de ese modelo.

### 1.22 Distribuciones y pruebas de hipótesis

Las funciones de probabilidad cubren la normal estándar, la t de
Student, la chi-cuadrado, la binomial y la de Poisson. La familia
normal admite uno o tres argumentos, un solo argumento es la normal
estándar:

```epher
normcdf(1.96)
invnorm(0.975)
normcdf(12, 10, 2)
```

`normpdf(x[, mu, sigma])`, `normcdf(x[, mu, sigma])`, `invnorm(p[,
mu, sigma])`; `tpdf(x, df)`, `tcdf(x, df)`, `invt(p, df)`;
`chi2pdf(x, df)`, `chi2cdf(x, df)`, `invchi2(p, df)`;
`binompdf(k, n, p)`, `binomcdf(k, n, p)`; `poissonpdf(k, lambda)`,
`poissoncdf(k, lambda)`. Las funciones `inv*` responden a la pregunta
inversa: `invt(0.975, 10)` es el valor de t bajo el cual está el
97.5 % de la masa.

Las pruebas toman una lista de datos e informan el estadístico y el
valor p bilateral como texto de presentación; los intervalos informan
`(bajo, alto)` al nivel que usted nombre:

```epher
d = {12, 15, 14, 16, 13, 15, 14, 17}
ttest(d, 14)
tinterval(d, 0.95)
ztest(d, 14, 1.5)
chisq_gof({20, 30, 25, 25}, {25, 25, 25, 25})
```

```text
{12, 15, 14, 16, 13, 15, 14, 17}
t = 0.8819, p = 0.4071
(13.1594, 15.8406)
z = 0.9428, p = 0.3458
chi2 = 2, p = 0.5724
```

`ttest(datos, mu0)` y `tinterval(datos, nivel)` usan la desviación
estándar muestral (n−1); `ztest(datos, mu0, sigma)` y
`zinterval(datos, sigma, nivel)` necesitan el sigma conocido.
`chisq_gof(observados, esperados)` es la prueba de bondad de ajuste
con k−1 grados de libertad. Los resultados son textos de presentación:
legibles y copiables, pero la aritmética no puede tocarlos.

Dos pruebas más comparten la misma forma. **anova(lista1, lista2, …)** es el análisis de varianza de una vía sobre dos o más grupos (las longitudes desiguales están bien) e informa F con su valor p:

```epher
anova({1, 2, 3}, {4, 5, 6}, {7, 8, 9})
```

```text
F = 27, p = 0.001
```

**ttestpaired(a, b)** es la prueba t emparejada: toma las diferencias de dos listas de la misma longitud y las contrasta contra 0, la prueba de "antes y después" del aula:

```epher
ttestpaired({80, 85, 90}, {82, 84, 91})
```

```text
t = -0.7559, p = 0.5286
```

### 1.23 Gráficos de datos

La familia de gráficos también acepta listas: un diagrama de
dispersión, un histograma y un diagrama de caja. Un gráfico de datos
ocupa el panel solo, como un sistema solar, el comando más reciente
gana, y `graph clear` lo vacía.

```epher
x = {1, 2, 3, 4, 5}
y = {2.1, 4.2, 5.8, 8.1, 9.9}
graph scatter(x, y)
```

```epher
graph histogram({1, 2, 2, 3, 3, 3, 4, 5})
```

```epher
graph boxplot({1, 2, 2, 3, 3, 3, 9})
```

**scatter(xs, ys)** dibuja los puntos y, con dos o más, la recta de
mínimos cuadrados, con la leyenda `y = a*x + b (r = …)`.
**histogram(datos[, clases])** dibuja un histograma de frecuencias; el
número de clases es opcional (regla de Sturges por defecto) y debe ser
un entero entre 1 y 50. **boxplot(datos)** dibuja el diagrama de caja:
mínimo, Q1, mediana, Q3, máximo, con bigotes hasta los extremos. La
ventana se abre ajustada a los datos, las palabras clave `from a to
b` siguen sin aplicarse, y una vez dibujada, la imagen se acerca igual
que un gráfico de curvas: la rueda del ratón, el pellizco y el
deslizador de zoom funcionan, y la exportación guarda lo que muestra el
panel.

Una tercera palabra opcional elige el modelo: `graph scatter(xs, ys, quadreg)` (o expreg, powreg, logreg) dibuja ese ajuste en lugar de la recta.
### 1.24 Números aleatorios

`random()` sortea un número uniforme en `[0, 1)`, `random(a, b)` uno en
`[a, b)`, y `randint(a, b)` un número entero del intervalo cerrado
`[a, b]`, una tirada de dados:

```epher
randseed(7)
randint(1, 6)
```

```text
7
3
```

La secuencia es reproducible: `randseed(n)` reinicia el generador con `n`
y lo muestra, así que la misma semilla repite los mismos sorteos en cada
sesión y en cada interfaz.

**randn(mu, sigma)** extrae de la distribución normal con media mu y desviación estándar sigma (Desmos la llama randomNormal, TI la llama randNorm):

```epher
randseed(7)
randn(0, 1)
```

```text
7
1.36499229746
```

La misma semilla repite las mismas extracciones, exactamente como las uniformes.

### 1.25 Unidades y conversión

Un número seguido de una unidad se convierte en una *cantidad*: el
valor en unidades del SI más sus dimensiones. La tabla de unidades
cubre las unidades base y derivadas del SI (`m`, `s`, `kg`, `A`, `K`,
`mol`, `cd`, `Hz`, `N`, `Pa`, `J`, `W`, `C`, `V`, `F`, `ohm`, `S`,
`Wb`, `T`, `H`, `lm`, `lx`, `Bq`, `Gy`, `Sv`), las unidades cotidianas
(`min`, `hr`, `d`, `yr`, `L`, `t`, `bar`, `atm`, `torr`, `psi`, `eV`,
`mile`, `yd`, `ft`, `inch`, `nmi`, `lb`, `oz`, `gal`, `qt`, `pt`,
`mph`, `knot`) y los sufijos de astronomía de la sección 1.29. Las
unidades compuestas encadenan: `60 mile/hr` y `5 m/s^2` son unidades
individuales.

```epher
60 mile/hr
```

```text
60 mile/hr
```

Los prefijos del SI escalan cualquiera de ellas: `k M G T m µ n p` son
kilo, mega, giga, tera, mili, micro, nano, pico, `5 km`, `3 MPa`,
`1 GHz` funcionan, y `2 kg` es el propio kilogramo.

Las dimensiones se comprueban: sumar o comparar cantidades con
unidades distintas da error en lugar de mezclar metros y segundos:

```epher
5 m + 3 s
```

```text
error: dimension error: cannot add 5 m and 3 s
```

La aritmética compone las dimensiones: `5 m * 3 m` es `15 m^2`,
`(3 m)^2` es `9 m^2`, `sqrt(4 m^2)` es `2 m`, y una expresión completa
cuyas dimensiones se cancelan vuelve a ser un número ordinario
(`5 m / 5 m` es `1`). Los resultados prefieren el nombre derivado
exacto cuando las dimensiones coinciden con uno, `5 kg * 3 m / 1 s^2`
responde `15 N`.

**Conversión.** `expr in unidad` (o `expr -> unidad`) muestra una
cantidad en la unidad nombrada; las dimensiones deben coincidir. `in`
liga con la menor prioridad de los operadores, así que `5 m + 3 m in
km` convierte la suma entera:

```epher
72 km/hr in m/s
```

```text
20 m/s
```

```epher
2 m^2 in cm^2
```

```text
20000 cm^2
```

Las escalas de temperatura (Celsius, Fahrenheit) no son unidades aquí,
los kelvins sí, y `K` funciona como cualquier otra.


### 1.26 Operaciones bit a bit

Los literales de base de la sección 1.15 están hechos para esto:
`0b101`, `0o17`, `0xFF`. Los operadores bit a bit trabajan con números
enteros y responden con enteros exactos:

```epher
0xFF & 0x0F
```

```text
15
```

| Operador | Significado |
|---|---|
| `a & b` | y bit a bit |
| `a \| b` | o bit a bit |
| `a xor b` | o exclusivo bit a bit |
| `~a` | no bit a bit (complemento a dos) |
| `a << n` | desplazar a la izquierda (multiplicar por 2^n) |
| `a >> n` | desplazar a la derecha, aritmético (dividir por 2^n, redondeando hacia abajo) |

Los resultados son enteros `big` exactos, así que `1 << 60` conserva
cada dígito. El tamaño de palabra es de 64 bits por defecto: los
resultados se leen como complemento a dos con signo, así que `~0` es
-1 y `1 << 100` envuelve a 0. `bits(n)` cambia el tamaño de palabra a
8, 16, 32 o 64, y `bits()` lo informa:

```epher
bits(8)
~0
```

```text
8
-1
```

Un desplazamiento negativo invierte la dirección (`8 << -1` es `4`).
El `and` y `or` booleanos conservan sus significados; `&` y `|` son
las grafías bit a bit.


### 1.27 Relaciones implícitas

Una ecuación con dos incógnitas se dibuja como una curva: la familia de gráficos muestrea la relación con marching squares y traza su contorno cero. El círculo, la parábola y la recta vertical, cada uno con un solo comando:

```epher
graph x^2 + y^2 == 1
```

```epher
graph y == x^2
```

```epher
graph x == 2
```

La relación se muestrea sobre el cuadrado de `from a to b` (o la ventana por defecto), así que `graph x^2 + y^2 == 1 from -2 to 2` encaja la ventana del círculo. Todo lo que hace una curva aplica: la leyenda rotula la ecuación, los deslizadores animan sus constantes, y la imagen se amplía, desplaza y exporta como cualquier otra. Los rellenos de desigualdad (`y < …`, `y > …`) siguen siendo curvas sombreadas; una relación no tiene puntos de interés.


### 1.28 Matrices

Una matriz es una rejilla de números, escrita como filas de listas:
`[[1, 2], [3, 4]]` es la matriz 2×2. `+` y `-` son elemento a elemento
(con formas que coinciden), `*` es el producto matricial, un número
escala elemento a elemento, y `^` es la potencia matricial entera
(`A ^ 0` es la identidad, así que las potencias necesitan matrices
cuadradas). `M[2][1]` es el elemento de la fila 2, columna 1, las
filas se indexan como listas, desde 1.

```epher
[[1, 2], [3, 4]] * [[5, 6], [7, 8]]
```

```text
[[19, 22], [43, 50]]
```

Las funciones matriciales cubren el mínimo del aula: `det(M)` (solo
cuadradas), `inv(M)` (las singulares dan error), `transpose(M)`,
`trace(M)` (cuadradas), `dim(M)` (la lista `{filas, columnas}`), y
`ref(M)` con `rref(M)` para la reducción por filas. Los sistemas
lineales se resuelven con rref sobre la matriz aumentada:

```epher
rref([[2, 1, 5], [1, -1, 1]])
```

```text
[[1, 0, 2], [0, 1, 1]]
```

Las filas leen `x = 2`, `y = 1`, la última columna de la matriz
aumentada reducida. Las fracciones exactas se muestran dentro de las
matrices como en las listas, así que `inv([[1, 2], [3, 4]])` muestra
`[[-2, 1], [3/2, -1/2]]`.


### 1.29 Astronomía y el sistema solar

epher habla astronomía: sufijos de unidad, constantes físicas, funciones de
calendario y tiempo, y una efeméride en vivo para el Sol, la Luna, los
planetas y Plutón. Todo funciona sin conexión.

**Unidades que hablan astronomía.** Escribe un número seguido de un sufijo
de unidad y epher lo convierte a unidades SI al instante:

| Sufijo | Unidad | Convierte a |
|---|---|---|
| `AU` o `au` | unidad astronómica | metros |
| `pc` | pársec | metros |
| `ly` | año luz | metros |
| `deg` | grado | radianes |
| `arcmin`, `arcsec` | minuto y segundo de arco | radianes |
| `min`, `hr`, `d`, `yr` | minuto, hora, día, año juliano | segundos |
| `Jy` | jansky | W m-2 Hz-1 |

```epher
3.2 AU in m
```

```text
478713186240 m
```

```epher
sin(30 deg)
```

```text
0.5
```

Un ejemplo resuelto por sufijo, listo para copiar:

| Sufijo | Prueba | Resultado |
|---|---|---|
| `AU`, `au` | `1 au in km` | `149597870.7 km` |
| `pc` | `pc / au` | `206264.806247` (au per parsec) |
| `ly` | `ly / au` | `63241.0770843` (au per light year) |
| `deg` | `90 deg in rad` | `1.57079632679` |
| `arcmin` | `sin(1 arcmin)` | `0.000290888204563` |
| `arcsec` | `sin(1 arcsec)` | `0.00000484813681108` |
| `min` | `1 min in s` | `60 s` |
| `hr` | `1 hr in min` | `60 min` |
| `d` | `1 d in hr` | `24 hr` |
| `yr` | `1 yr in d` | `365.25 d` |
| `Jy` | `mag2jy(0) Jy` | `3631 Jy` |

Los sufijos son parte de la gramática: ninguna constante propia puede
cambiar lo que significa `3.2 AU`, y `h` sigue siendo la constante de
Planck; las horas se escriben `hr`. Las funciones devuelven conteos en
unidades naturales; un sufijo convierte un conteo a SI, así que
`mag2jy(20)` es un conteo en janskys y `mag2jy(20) Jy` es el mismo flujo
en vatios por metro cuadrado y hercio.

**Constantes astronómicas.** `au`, `pc`, `ly`, `c`, `g`, `h`, `h_bar`,
`k_b`, `sigma_sb`, `m_sun`, `r_sun`, `l_sun`, `m_earth`, `r_earth`, `m_moon`, `r_moon` funcionan
como `pi`, y puedes ensombrecerlas con tus propias constantes.

Un ejemplo por constante, listo para copiar:

| Constante | Magnitud | Prueba | Resultado |
|---|---|---|---|
| `au` | unidad astronómica | `1 au in km` | `149597870.7 km` |
| `pc` | pársec | `pc / au` | `206264.806247` |
| `ly` | año luz | `ly / au` | `63241.0770843` |
| `c` | velocidad de la luz (m/s) | `c / 1000` | `299792.458` (km/s) |
| `g` | gravedad estándar (m/s²) | `g` | `9.80665` |
| `h` | constante de Planck (J·s) | `h` | `0.000000000000000000000000000000000662607015` |
| `h_bar` | constante de Planck reducida | `h_bar` | `0.000000000000000000000000000000000105457181765` |
| `k_b` | constante de Boltzmann (J/K) | `k_b` | `0.00000000000001380649` |
| `sigma_sb` | constante de Stefan-Boltzmann | `sigma_sb * 5772 ^ 4` | `12902411456/205` (el flujo de la superficie del Sol, unos 62,9 MW/m²) |
| `m_sun` | masa solar (kg) | `m_sun / m_earth` | `332954.355179` |
| `r_sun` | radio solar (m) | `r_sun / r_earth` | `109.197928112` |
| `l_sun` | luminosidad solar (W) | `l_sun / (4 * pi * (1 au) ^ 2)` | `1361.16646541` (la constante solar) |
| `m_earth` | masa terrestre (kg) | `m_earth / m_moon` | `81.342958322` |
| `r_earth` | radio terrestre (m) | `r_earth / r_moon` | `3.66697363877` |
| `m_moon` | masa lunar (kg) | `m_moon / m_earth` | `0.0122936271391` |
| `r_moon` | radio lunar (m) | `r_earth / r_moon` | `3.66697363877` |


**Fechas y tiempo.** `jd(y, m, d [, hr])` y `mjd(...)` convierten una fecha
de calendario en fecha juliana; `now()` lee el instante actual:

```epher
jd(2000, 1, 1, 12)
```

```text
2451545
```

`delta_t(jd)` es la corrección TT - UT1, y `lst(jd, lon)` es el tiempo

```epher
mjd(2000, 1, 1, 12)
```

```text
51544.5
```

```epher
delta_t(jd(2026, 1, 1))
```

```text
69.1
```

```epher
lst(jd(2026, 6, 21), 0)
```

```text
17.9472349955
```

**Leer de vuelta un día juliano.** Un día juliano es solo un contador de días: hay que traducirlo antes de que se lea como fecha. La conversión estándar de la astronomía (Meeus, «Astronomical Algorithms», cap. 7; la rutina `jd2cal` de la IAU SOFA) convierte un JD en la **fecha del calendario gregoriano** y la **hora del reloj en UT**; la notación es la fecha-hora **ISO 8601** que imprimen JPL Horizons y astropy. epher tiene las tres formas como funciones integradas: `date(jd)` da el `{year, month, day}`, `time(jd)` da la hora como `{hour, minute, second}` en UT, y `iso(jd)` escribe el instante completo como texto `YYYY-MM-DDTHH:MM:SS`:

```epher
iso(jd(2000, 1, 1, 12))
```

```text
2000-01-01T12:00:00
```

```epher
date(jd(2000, 1, 1, 12))
```

```text
{2000, 1, 1}
```

```epher
time(jd(2000, 1, 1, 12))
```

```text
{12, 0, 0}
```

Las tres son la inversa exacta de `jd()`: `jd()` de lo que devuelve `date()` vuelve a ser el JD original. El cambio de calendario del 1582-10-15 está contemplado: los JD a partir de `2299160.5` se leen como fechas gregorianas, los anteriores como julianas, y `iso(0)` es la propia época, `-4712-01-01T12:00:00`. `time()` redondea al segundo más próximo; `iso()` deja que medio segundo pase al día siguiente para que la fecha-hora siga siendo fiel al instante. Los JD por debajo de `0` quedan fuera del rango del calendario y dan un error de dominio.
sideral local en horas para una longitud este en grados.

**Horas, minutos y segundos.** `hms2deg(h, m, s)` convierte ascensión recta
a grados, `dms2deg(d, m, s)` un ángulo sexagesimal, y `deg2hms(x)` /
`deg2dms(x)` escriben un ángulo como texto:

```epher
deg2hms(90)
```

```text
6h 0m 0s
```

```epher
hms2deg(6, 42, 14)
```

```text
12067/120
```

```epher
dms2deg(-23, 26, 0)
```

```text
-703/30
```

```epher
deg2dms(-23.4333)
```

```text
-23° 26' 0"
```

**El cielo, cuantificado.** Da a cada función un número de cuerpo:
Mercurio 1, Venus 2, Marte 4, Júpiter 5, Saturno 6, Urano 7, Neptuno 8,
Plutón 9, Sol 10, Luna 11 (la Tierra es 3, la observadora, nunca un
objetivo).

| Función | Significado |
|---|---|
| `ra(b, jd)`, `decl(b, jd)` | ascensión recta y declinación geocéntricas (grados) |
| `dist(b, jd)` | distancia en UA |
| `alt(b, jd, lat, lon)`, `az(b, jd, lat, lon)` | altura y acimut topocéntricos (grados, verdaderos) |
| `rise(b, jd, lat, lon)`, `set(...)`, `transit(...)` | eventos del día solar local, como fechas julianas |
| `mag(b, jd)` | magnitud aparente |
| `phase(b, jd)`, `illum(b, jd)` | ángulo de fase (grados) y fracción iluminada |
| `diam(b, jd)` | diámetro angular (grados) |
| `satx(5, s, jd)`, `saty(5, s, jd)`, `satz(5, s, jd)` | una luna de Júpiter (s 1-4: Io, Europa, Ganymede, Callisto) o de Saturno (s 1-8: Mimas, Enceladus, Tethys, Dione, Rhea, Titan, Hyperion, Iapetus), en radios del planeta (x oeste, y norte, z hacia ti) |
| `satsep(5, s, jd)` | separación de la luna al centro del planeta, en segundos de arco |
| `satphen(5, s, jd)` | estado de la luna: 0 visible, 1 tránsito, 2 ocultada, 3 en eclipse, 4 tránsito de sombra |

```epher
decl(10, jd(2000, 6, 21, 1.8))
```

```text
23.437882351
```

Los accesores restantes en acción, un ejemplo de cada (las fechas usan Greenwich, 51.4779 N, 0 E):

```epher
ra(10, jd(2000, 1, 1, 12))
```

```text
281.278205832
```

```epher
dist(4, jd(2026, 6, 1))
```

```text
2.18405254195
```

```epher
alt(10, jd(2026, 6, 21, 11.97), 51.4779, 0)
```

```text
61.950168
```

```epher
az(10, jd(2026, 6, 21, 11.97), 51.4779, 0)
```

```text
178.2365282
```

```epher
mag(11, jd(2026, 6, 21))
```

```text
-9.66497374724
```

```epher
phase(11, jd(2026, 6, 21))
```

```text
100.83
```

```epher
illum(11, jd(2026, 6, 21))
```

```text
0.4061
```

```epher
diam(11, jd(2026, 6, 21))
```

```text
0.519678138889
```

rise, set y transit responden en días julianos; `iso()` (arriba) los lee de vuelta:

```epher
iso(rise(10, jd(2026, 6, 21), 51.4779, 0))
```

```text
2026-06-21T03:42:47
```

```epher
iso(transit(10, jd(2026, 6, 21), 51.4779, 0))
```

```text
2026-06-21T12:01:49
```

```epher
iso(set(10, jd(2026, 6, 21), 51.4779, 0))
```

```text
2026-06-21T20:20:50
```

Latitudes y longitudes son grados, este positivo. Las posiciones son
geocéntricas salvo que se dé un observador. Plutón usa una órbita
aproximada honesta a un minuto de arco, muy por debajo de la precisión de
los demás cuerpos; los eclipses y las búsquedas de conjunciones no están
incluidos.

**Óptica y luz.** `kepler(M, e)` resuelve la ecuación de Kepler,
`airmass(alt)` es la masa de aire sec(z), `dawes(d)` es el poder de
resolución de una apertura de d milímetros en segundos de arco, y
`dist_mod(mu)` convierte un módulo de distancia en pársecs.

`mag2jy(m)` y `jy2mag(f)` convierten entre magnitud y densidad de flujo:

```epher
kepler(0.3, 0.1)
```

```text
0.333333124406
```

```epher
airmass(30)
```

```text
2
```

```epher
dawes(100)
```

```text
1.16
```

```epher
dist_mod(10)
```

```text
1000
```

```epher
mag2jy(0)
```

```text
3631
```

```epher
jy2mag(363.1)
```

```text
2.5
```

**Estaciones.** `march_equinox(year)`, `june_solstice(year)`,
`september_equinox(year)` y `december_solstice(year)` devuelven la fecha
juliana de cada cambio de estación:

```epher
march_equinox(2000)
```

```text
1012520636/413
```

```epher
june_solstice(2000)
```

```text
2451716.57464
```

```epher
september_equinox(2000)
```

```text
2451810.22761
```

```epher
iso(december_solstice(2000))
```

```text
2000-12-21T13:37:50
```

**El sistema solar en 3D.** El comando `solar3d` dibuja todo el sistema:
el Sol y los nueve planetas (Mercurio a Neptuno, y Plutón), cada órbita
como una curva, cada planeta como un punto, con una estela que se
desvanece y muestra dónde estaba y hacia dónde se mueve. La Luna no se
dibuja: a esta escala cae sobre la Tierra con un margen de un píxel. La
línea bajo el título nombra el instante que estás mirando, como fecha y
hora UTC con el día juliano al lado
(`2020-07-01 00:00 UTC · JD 2459031.5`), y sigue al deslizador de tiempo
cuando se mueve:

```epher
solar3d jd(2020, 7, 1)
```

Todo panel solar tiene un deslizador de tiempo. Si el tiempo es una
constante que puedes ajustar, el deslizador es esa constante: da el tiempo
como `const t = now(); solar3d t` y pulsa el botón de reproducir para ver
moverse los planetas. Un tiempo literal como `solar3d jd(2020, 7, 1)` o
`solar3d now()` recibe un deslizador propio, etiquetado `t`, ligado al
instante dibujado: arrástralo o reprodúcelo y la escena se mueve, mientras
tu expresión sigue en el historial exactamente como la escribiste. El
valor del deslizador se lee como la misma fecha y día juliano, y su pista
permanece quieta mientras arrastras (un arrastre mueve la fecha en
proporción al puntero; la pista solo se recentra cuando cambia el panel:
una nueva expresión, un cambio en la leyenda, un preajuste, un cambio de
barrido o el inicio de la reproducción). El control **Sweep** bajo el
deslizador de tiempo elige qué cubre un ciclo de reproducción: **Inner**
es una órbita de Marte, **Giants** una de Júpiter, **All** la órbita más
externa en pantalla, así puedes ver viajar los planetas interiores con
todo el sistema aún a la vista. Empieza en **All** y muestra qué banda
está activa, y una nueva expresión solar o **Clear graph** lo devuelve a
**All**.

El Sol siempre se muestra y no tiene casilla; se dibuja al final, así que
los planetas nunca lo tapan. Desmarca un planeta en la leyenda para
ocultar su órbita, estela y punto (el marco se reajusta a lo que queda, y
un barrido **All** lo sigue), o usa los botones **Show** junto a la
leyenda: **Inner** muestra de Mercurio a Marte, **Giants** de Júpiter a
Neptuno, **All** todos los planetas incluido Plutón. Los puntos conservan
su tamaño en todos los zooms (los planetas 4 píxeles, el Sol 6), así que
acercarse abre las órbitas en vez de agrandar los planetas. Arrastra o
usa las flechas para orbitar, `clear` para vaciar y
`solar3d save file.svg` para exportar lo que muestra el panel, sin los planetas ocultos,
en la TUI igual que en las aplicaciones. La línea bajo la gráfica dice lo
mismo en breve: arrastra para orbitar, rueda o pellizco para hacer zoom,
flechas para orbitar, desmarca un planeta para ocultarlo, el barrido elige
qué cubre un ciclo de reproducción y el botón de reproducción mueve el
deslizador de tiempo.

La efeméride la calcula el crate solar-ephemeris
(github.com/Protonmatter/sol), validado contra JPL Horizons; gracias a su
autor. La precisión es de clase arcsecond para el Sol, la Luna y los
planetas a lo largo de unos 5000 años alrededor del presente.
**Rotaciones: cuaterniones.** Un cuaternión es un número de cuatro partes que porta un giro. epher da a los cuaterniones su tratamiento completo en la sección 1.30: el álgebra, el mapa de rotación, las matrices de rotación, slerp y los nombres reservados `j` y `k`. La parte astronómica de la historia es el horizonte: `qeq2hor` más abajo gira un vector unitario ecuatorial al sistema del observador, así que una sola rotación lleva una estrella de ascensión recta y declinación a altura y acimut.

**El horizonte como rotación.** `qeq2hor(jd, lat, lon)` da el cuaternión
que gira un vector unitario ecuatorial al sistema horizontal del
observador, cuyos ejes son este, norte y arriba. Una estrella es un
vector unitario construido con su `ra` y `decl`; gíralo y lee la altura y
el acimut, y coinciden con `alt`/`az` (al segundo de arco para una
estrella o un planeta; para la Luna usa `alt`/`az`, porque su paralaje es
casi un grado):

```epher
const t = 2460000.5
sun = {cos(decl(10, t) deg) * cos(ra(10, t) deg), cos(decl(10, t) deg) * sin(ra(10, t) deg), sin(decl(10, t) deg)}
h = qrot(qeq2hor(t, 51.5, -0.12), sun)
deg(asin(h[3])) - alt(10, t, 51.5, -0.12)
deg(atan2(h[1], h[2])) + 360 - az(10, t, 51.5, -0.12)
```

```text
{0.914303104842, -0.371610460864, -0.161107100565}
{-0.0585591573677, 0.670732553317, -0.739383978058}
0.00165243764796
-0.00000103645606941
```

Las dos diferencias son del orden del segundo de arco; la paralaje del
Sol (8,8 segundos de arco) es el término mayor, por eso una estrella
coincide hasta el redondeo. Las constantes y funciones están en la
[referencia](../../reference/#9-built-in-constants).


### 1.30 Cuaterniones

Un cuaternión es un número de cuatro partes, escrito `w + xi + yj + zk` con
la parte escalar primero. Extiende los números complejos (sección 1.18):
donde un valor complejo tiene una sola unidad, `i`, un cuaternión tiene
tres, `i`, `j` y `k`, así que la suma de cuatro términos es un solo literal:

```epher
1 + 2i + 3j + 4k
```

```text
1 + 2i + 3j + 4k
```

`quaternion(w, x, y, z)` escribe el mismo valor, con las partes en orden:

```epher
quaternion(1, 2, 3, 4)
```

```text
1 + 2i + 3j + 4k
```

Las partes salen de nuevo con `re`, `im`, `qw`, `qx`, `qy` y `qz`:

```epher
re(1 + 2i + 3j + 4k)
im(1 + 2i + 3j + 4k)
qx(1 + 2i + 3j + 4k)
```

```text
1
{2, 3, 4}
2
```

La pantalla se queda corta donde puede: un cuaternión sin parte vectorial
se muestra como un número simple, y uno sin parte escalar se muestra sin
ella.

```epher
qw(1 + 2i + 3j + 4k)
ln(qaxis({0, 0, 1}, 90 deg))
```

```text
1
0.785398163397k
```

(El logaritmo se explica más abajo.)

**El álgebra.** La multiplicación es la de Hamilton: cada unidad elevada al
cuadrado da -1, y unidades distintas anticonmutan, `i * j = k` mientras
`j * i = -k`:

```epher
i * j
j * i
k * k
```

```text
k
-k
-1
```

Los números reales y los valores complejos participan directamente; la
respuesta es un cuaternión. Las cantidades, las listas, las matrices y los
tipos numéricos exactos no se convierten en cuaterniones.

```epher
2 * (1 + 2i + 3j + 4k)
(1 + 2i) * quaternion(0, 0, 0, 1)
```

```text
2 + 4i + 6j + 8k
-2j + k
```

Una costumbre que aprender: las unidades se atan a su número como en el
álgebra, así que en `4k * q` la multiplicación ocurre antes de que termine
la cadena de `+`. Solo la parte `4k` encuentra a `q`:

```epher
1 + 2i + 3j + 4k * quaternion(2, 0, 0, 1)
(1 + 2i + 3j + 4k) * quaternion(2, 0, 0, 1)
```

```text
-3 + 2i + 3j + 8k
-2 + 7i + 4j + 9k
```

Pon paréntesis al literal completo cuando quieres el producto completo. Es
la misma regla que usa Python para sus literales complejos.

El resto del repertorio es el conjugado, el módulo, el cuaternión unitario,
el inverso y la división (que multiplica por el inverso):

```epher
conj(1 + 2i + 3j + 4k)
abs(1 + 2i + 3j + 4k)
qunit(quaternion(1, 2, 3, 4))
quaternion(1, 2, 3, 4) * qinv(quaternion(1, 2, 3, 4))
(1 + 2i + 3j + 4k) / quaternion(1, 2, 3, 4)
```

```text
1 - 2i - 3j - 4k
5.47722557505
0.182574185835 + 0.36514837167i + 0.547722557505j + 0.73029674334k
1 - 0.0000000000000000277555756156k
1 - 0.0000000000000000277555756156k
```

`q * qinv(q)` da 1 salvo el redondeo de coma flotante, porque el inverso
divide por el módulo al cuadrado. La igualdad compara parte por parte; no
hay orden entre cuaterniones, y `q == 3` es un error de tipos, no falso.

```epher
qz = qaxis({0, 0, 1}, 90 deg)
qz == qaxis({0, 0, 1}, 90 deg)
qz == qaxis({0, 0, 1}, 91 deg)
```

```text
0.707106781187 + 0.707106781187k
true
false
```

**Los cuaterniones portan giros.** Un cuaternión unitario codifica una
rotación de un ángulo alrededor de un eje. `qaxis(axis, angle)` construye
el giro: el eje es una lista de 3 elementos, el ángulo va en radianes y
`90 deg` convierte grados. `qrot(q, v)` gira el vector de 3 elementos `v`
mediante `q`; `q * {1, 0, 0}` se rechaza, porque la rotación va por
nombre:

```epher
qz = qaxis({0, 0, 1}, 90 deg)
qrot(qz, {1, 0, 0})
deg(qangle(qz))
qaxis(qz)
```

```text
0.707106781187 + 0.707106781187k
{0.000000000000000222044604925, 1, 0}
90
{0, 0, 1}
```

La primera coordenada minúscula es redondeo de coma flotante, no una
respuesta equivocada: `cos(45 deg)` no es una fracción binaria exacta.

Multiplicar cuaterniones compone giros, el de la derecha primero: en
`qrot(p * q, v)`, `q` gira `v`, y después `p` gira el resultado:

```epher
qz = qaxis({0, 0, 1}, 90 deg)
qx = qaxis({1, 0, 0}, 90 deg)
qrot(qz * qx, {1, 0, 0})
qrot(qz * qx, {0, 0, 1})
```

```text
0.707106781187 + 0.707106781187k
0.707106781187 + 0.707106781187i
{0.000000000000000222044604925, 1, 0}
{1, -0.000000000000000222044604925, 0.000000000000000222044604925}
```

A `{1, 0, 0}` el giro alrededor de `x` no lo mueve y aterriza en `y`;
`{0, 0, 1}` el giro en `x` lo lleva a `-y` y luego el giro en `z` lo lleva
a `x`.

Toda rotación tiene dos nombres: `q` y `-q` son la misma rotación.
`qangle` responde un ángulo en `0..2pi`, así que los dos nombres se leen
como `t` y `2pi - t`:

```epher
qz = qaxis({0, 0, 1}, 90 deg)
deg(qangle(qz))
deg(qangle(-qz))
```

```text
0.707106781187 + 0.707106781187k
90
270
```

`q2m` y `m2q` hacen el puente a la matriz de rotación de 3x3. El puente
sigue la convención de SPICE, y `m2q` responde siempre el representante
cuya parte escalar no es negativa:

```epher
q3 = qaxis({1, 1, 1}, 120 deg)
q2m(q3)
m2q(q2m(q3))
```

```text
0.5 + 0.5i + 0.5j + 0.5k
[[0, -0.000000000000000111022302463, 1], [1, 0, -0.000000000000000111022302463], [-0.000000000000000111022302463, 1, 0]]
0.5 + 0.5i + 0.5j + 0.5k
```

Una rotación de 120 grados alrededor de la diagonal lleva `x` a `y` a `z`,
por eso la matriz es una permutación de la identidad (salvo redondeo).

**Exponencial, logaritmo y potencias.** Para un cuaternión unitario, `exp`
y `ln` son el mapa de rotación: `exp(u * a)` es el cuaternión
`cos(a) + u * sin(a)`, y `ln` va en el otro sentido y responde el eje `u`
por el ángulo codificado. `exp(quaternion(0, 0, 0, pi / 2))` es la
codificación de un cuarto de giro, `k`, y `ln` de un giro de 90 grados
responde el eje por 45 grados:

```epher
exp(quaternion(0, 0, 0, pi / 2))
ln(qaxis({0, 0, 1}, 90 deg))
exp(ln(qaxis({0, 0, 1}, 90 deg)))
```

```text
0.0000000000000000612323399574 + k
0.785398163397k
0.707106781187 + 0.707106781187k
```

`sqrt` divide el giro a la mitad, `^` con un número entero lo repite, y
`exp(ln(q))` regresa exactamente:

```epher
sqrt(qaxis({0, 0, 1}, 90 deg))
q30 = qaxis({0, 0, 1}, 30 deg)
q30 ^ 3
```

```text
0.923879532511 + 0.382683432365k
0.965925826289 + 0.258819045103k
0.707106781187 + 0.707106781187k
```

La raíz del giro de 90 grados es el giro de 45 grados, y el cubo del giro
de 30 grados da el giro de 90 grados.

`log` sigue en base 10, también con cuaterniones: es `ln(q)` dividido
entre `ln(10)`, parte por parte. Usa `ln` para el mapa de rotación y `log`
cuando quieras el logaritmo decimal:

```epher
log(qaxis({0, 0, 1}, 90 deg))
```

```text
0.34109408846k
```

La familia trigonométrica (`sin`, `cos` y compañía) rechaza los
cuaterniones.

**Interpolación: qslerp.** `qslerp(q1, q2, t)` recorre el camino más corto
entre dos giros sobre la esfera de los cuaterniones unitarios: `t = 0`
responde `q1`, `t = 1` responde `q2`, y los valores fuera de `[0, 1]`
siguen caminando por el mismo círculo máximo:

```epher
qslerp(quaternion(1, 0, 0, 0), qaxis({0, 0, 1}, 90 deg), 0.5)
qslerp(qaxis({0, 0, 1}, 30 deg), qaxis({0, 0, 1}, 90 deg), 0.5)
qslerp(qaxis({0, 0, 1}, 30 deg), qaxis({0, 0, 1}, 90 deg), 1.2)
```

```text
0.923879532511 + 0.382683432365k
0.866025403784 + 0.5k
0.62932039105 + 0.777145961457k
```

El primero es el giro intermedio, 45 grados alrededor de `z`; el segundo es
el giro de 60 grados entre 30 y 90; el tercero sigue caminando un 20 por
ciento más allá del extremo de 90 grados, hasta 108 grados.

Los nombres `i`, `j` y `k` están reservados y nunca pueden reasignarse
(sección 1.5). Un parámetro de función llamado `k` sigue siendo tuyo: la
reserva protege a las unidades, no a tu vocabulario.

Los cuaterniones ganan su sitio en la sección de astronomía: `qeq2hor`
(sección 1.29) construye la rotación de ecuatorial a horizontal, así que
una sola rotación lleva una estrella de ascensión recta y declinación a
altura y acimut.

### 1.31 Finanzas

epher habla de dinero tan bien como de astronomía: un solucionador de
valor del dinero en el tiempo, amortización de préstamos, interés y
análisis de flujos de caja, todo sin conexión. Todo en esta sección
devuelve números sencillos, no cadenas de divisa, así que las
respuestas no dependen de la moneda y vuelven directo a la
aritmética. Las tasas son siempre por periodo y en forma de fracción:
`0.08/12` es una tasa anual del 8% cobrada mensualmente, y `0.01` es
el 1% (el sufijo `%` de 1.2 también sirve: `6 * 100%` es 0.06).

**La convención de signos.** El solucionador sigue el estándar de las
calculadoras (TI): el dinero que pagas es negativo, el que recibes es
positivo. En un préstamo que tomaste, la entrega es negativa y las
cuotas son positivas; en un plan de ahorro, los depósitos son
negativos y el ahorro que recolectas es positivo. Un conjunto
coherente de cinco campos hace cero el saldo:

```text
pv*(1+r)^n + pmt*(1+r*begin)*((1+r)^n - 1)/r + fv = 0
```

Cambiar los signos (préstamo y cuotas ambos negativos) se lee como
«el dinero nunca cuadra», y el solucionador responde con un error de
dominio en lugar de un número sin sentido.

**Los cinco campos en palabras llanas.** Las letras vienen de la
tradición de las calculadoras; conviene explicarlas una vez. Un
periodo es un paso del problema: un mes en un préstamo mensual, un
año en uno anual. La tasa se escribe `r` en toda esta guía, nunca
`i` - `i` es la unidad imaginaria (1.18):

| Campo | Palabras llanas |
|---|---|
| `n` | el número de periodos: cuántos pagos o pasos de capitalización hay. Un préstamo de 30 años con cobro mensual dura n = 360 periodos. |
| `r` | la tasa de interés por periodo, como fracción (0.01 es 1 %). Una tasa anual del 8 % cobrada mensualmente es r = 0.08/12. |
| `pv` | el valor presente: lo que vale hoy el préstamo o la suma - el importe recibido, o el precio pagado ahora. |
| `pmt` | el pago: la cantidad fija que cambia de manos en cada periodo. |
| `fv` | el valor final: el saldo cuando termina el último periodo. 0 en un préstamo pagado; la meta de ahorro en un plan. |
| `begin` | 0 cuando los pagos caen al final de cada periodo (lo normal), 1 al principio (alquiler, la mayoría de los sueldos). |

**El solucionador de valor del dinero en el tiempo.** Cinco
funciones responden un campo dados los otros cuatro. Cada nombre dice
qué campo responde:

| Función | Responde |
|---|---|
| `tvm_pmt(n, r, pv, fv)` | el pago |
| `tvm_n(r, pv, pmt, fv)` | el número de periodos |
| `tvm_i(n, pv, pmt, fv)` | la tasa por periodo (el único nombre que conserva la letra antigua; la tasa misma siempre es `r`) |
| `tvm_pv(n, r, pmt, fv)` | el valor presente |
| `tvm_fv(n, r, pv, pmt)` | el valor final |

La hipoteca clásica del 8%: 360 pagos mensuales de 733.76 contra un
préstamo de 100,000:

```epher
tvm_pmt(360, 0.08/12, -100000, 0)
```

```text
733.764573879
```

El interés de toda la vida es el pago por el número de pagos menos el
préstamo:

```epher
tvm_pmt(360, 0.08/12, -100000, 0) * 360 - 100000
```

```text
164155.246597
```

`tvm_i` lee la tasa de vuelta desde una cuota ofrecida (algo inferior
al 8%/12, porque 733.76 está redondeado):

```epher
tvm_i(360, -100000, 733.76, 0)
```

```text
0.00666661199068
```

`tvm_n` responde «cuánto tiempo». Pagando 900 al mes en lugar del
mínimo:

```epher
tvm_n(0.08/12, -100000, 900, 0)
```

```text
203.163223431
```

Unos 203 meses en lugar de 360. Y la oferta del banco se comprueba a
sí misma: un préstamo de 100,000 al 5% con 536.82 al mes son
realmente 30 años:

```epher
tvm_n(0.05/12, 100000, -536.82, 0)
```

```text
360.002521488
```

(Fíjate en los signos invertidos: aquí el préstamo es dinero
recibido, así que es positivo, y los pagos son negativos.)

`tvm_fv` hace crecer un plan de ahorro: 200 al mes durante 40 años
al 6%:

```epher
tvm_fv(480, 0.06/12, 0, -200)
```

```text
398298.146866
```

`tvm_pv` pone precio a un flujo de pagos: lo que un fondo debe tener
hoy para pagar 1,500 al mes durante 20 años al 5%:

```epher
tvm_pv(240, 0.05/12, 1500, 0)
```

```text
-227287.969611
```

La respuesta es negativa porque comprar el fondo es dinero que sale
hoy. La otra dirección, cuánto apartar cada mes para llegar a una
meta, se pregunta a `tvm_pmt` con la meta como `fv`: 50,000 en diez
años al 5% cuestan 322 al mes:

```epher
tvm_pmt(120, 0.05/12, 0, -50000)
```

```text
321.994242862
```

Cada una de las cinco acepta un último argumento opcional `begin`: 0
significa pagos al final de cada periodo (lo predeterminado), 1 al
comienzo (una anualidad anticipada: el alquiler, la mayoría de los
sueldos). Los pagos a comienzo de periodo ganan interés un periodo
más, así que la cuota de la hipoteca baja un poco:

```epher
tvm_pmt(360, 0.08/12, -100000, 0, 1)
```

```text
728.90520584
```

La búsqueda de tasas cubre hasta el 100% por periodo y la de plazos
hasta diez millones de periodos; un problema fuera de esos rangos (o
un patrón de signos que nunca cuadra) reporta un error de dominio que
dice qué intentó.

**Amortización.** `amort(p, r, n, k)` es el saldo pendiente una vez
hechos k pagos del préstamo: `p` es el principal (el importe debido),
`r` la tasa por periodo, `n` el número total de pagos del préstamo,
`k` cuántos están hechos. Un préstamo nuevo (k = 0) muestra el
principal, uno pagado (k = n) cero:

```epher
amort(100000, 0.08/12, 360, 120)
```

```text
87724.7039064
```

Tras diez años de la hipoteca del 8%, aún se deben 87,725. Un bucle
(1.10) lo convierte en la tabla de amortización, una línea cada cinco
años:

```epher
for k in 0 to 360 step 60 do amort(100000, 0.08/12, 360, k)
```

```text
{100000, 95069.8567174, 87724.7039064, 76781.5595143, 60477.9628062, 36188.1192209, 0}
```

**Interés.** `simple_interest(p, r, t)` es `p*r*t` y
`compound_interest(p, r, n)` es `p*(1+r)^n - p`; `p` es el
principal, `r` la tasa (la anual en el primero, la por periodo en el
segundo), `t` los años y `n` los periodos. Ambos responden con el
interés ganado, no con el saldo:

```epher
simple_interest(1000, 0.05, 2)
```

```text
100
```

```epher
compound_interest(1000, 0.05, 2)
```

```text
102.5
```

El saldo en sí es aritmética sencilla, que es la gracia de los
números sencillos:

```epher
1000 * 1.05 ^ 2
```

```text
1102.5
```

Dos tasas cotidianas construidas igual. La tasa anual efectiva de un
6% nominal capitalizado mensualmente, y el tiempo de duplicación de
la regla del 72 al 6%:

```epher
(1 + 0.06/12) ^ 12 - 1
```

```text
0.0616778118645
```

```epher
72 / (6 * 100%)
```

```text
12
```

**Análisis de flujos de caja.** `npv(r, flows)` descuenta una lista
de flujos de caja a la tasa `r` por periodo: `flows[1]` es el desembolso de hoy y
el resto llega con un periodo de separación. `irr(flows)` encuentra
la tasa donde el valor actual neto es cero. Pagar 100 hoy y recibir
60 en cada uno de los próximos dos años:

```epher
npv(0.1, {-100, 60, 60})
```

```text
500/121
```

```epher
irr({-100, 60, 60})
```

```text
0.130662386292
```

La inversión rinde el 13,07%. (`500/121` es la visualización de
fracción exacta de epher, 1.14: el valor cuyo decimal se repite;
`dec(500/121)` lo escribe como 4.13223140496.) La regla de decisión:
toma el proyecto cuando `npv` a tu tasa mínima es positivo, es decir,
cuando `irr` supera la tasa mínima. Con una valla del 15% este
fracasa:

```epher
npv(0.15, {-100, 60, 60})
```

```text
-1300/529
```

Una lista de flujos cuyos términos nunca cambian de signo no tiene
una tasa con sentido; `irr` reporta un error de dominio en ese caso.

**Una línea para cada día.** La tasa compuesta anual de crecimiento
de una inversión que pasó de 1,000 a 2,400 en cinco años, y el
rendimiento real de un 7% nominal contra un 2% de inflación (la
visualización de fracción exacta otra vez; `dec(5/102)` da
0.0490196078431):

```epher
(2400/1000) ^ (1/5) - 1
```

```text
0.191357898167
```

```epher
1.07 / 1.02 - 1
```

```text
5/102
```

La colección de scripts trae 42 scripts de finanzas listos para usar
sobre estas diez funciones (cuatro carpetas: interés, inversión,
préstamos y ahorro), cada uno con una transcripción verificada contra
el motor (scripts.html los lista con resúmenes de una línea).

## 2. La aplicación web (PWA)

### 2.1 Cómo abrirla

La aplicación web está en:

```text
https://epher.org/pwa/
```

No necesita instalación. Funciona en cualquier navegador moderno, en
ordenador, móvil o tableta.

Esta guía también está integrada en la aplicación: abre **Help → In-app user
guide** en la barra de menús (toca **☰** en el móvil) para leerla dentro de
la app, en el idioma que tengas activo. Toca cualquier ejemplo de esa guía
para cargarlo en el campo de entrada. **Ayuda → Constantes** abre el explorador de constantes: todas las constantes agrupadas (Matemáticas, Astronomía, Física, Química), cada una con su valor y una breve descripción; toca una para insertar su nombre en el campo de entrada, y la caja de búsqueda filtra la lista.

### 2.2 Tu primer cálculo

1. Haz clic en el campo de texto (ya está enfocado cuando la página carga).
2. Escribe una expresión, por ejemplo `2 + 3 * 4`.
3. Pulsa **Intro** o haz clic en el botón **=**.

El resultado aparece en texto grande debajo del campo. Todo lo del capítulo
1 funciona aquí, incluidas variables, funciones y scripts. Cuando un
Una respuesta corta y única se queda en esa línea. Una respuesta más
larga - la salida de un script con varias respuestas, una tabla, un
número largo - aparece en el panel de resultados, el panel que también
muestra gráficas, con una respuesta por línea; en el teléfono el panel
se desliza a la vista por sí solo. A la izquierda de la respuesta hay un icono de copiar: al pulsarlo, los valores de la respuesta quedan en el portapapeles, uno por línea; las respuestas largas del panel de resultados se copian igual. El propio panel también se lee bien: los ecos de configuración de un script aparecen atenuados bajo los resultados etiquetados, la última línea etiquetada lleva el peso de la respuesta, las matrices se muestran como cuadrículas alineadas, los veredictos llevan una marca de verificación y el interruptor de números cortos muestra los valores con seis cifras significativas (el valor completo al pasar el cursor): copiar siempre envía los valores tal cual.

Mientras escribes un nombre, aparece una lista de sugerencias debajo del campo: las flechas mueven el resaltado, **Intro** o **Tab** acepta, **Esc** cierra, y un clic acepta sin salir del teclado. Cada sugerencia lleva una descripción breve de la función o constante. **F1** muestra la misma descripción de la palabra bajo el cursor en la barra de pistas sobre el teclado. Si lo primero que escribes en un campo vacío es un operador (`+ - * / ^ % !`), epher inserta `ans` por ti, y la línea continúa desde la respuesta anterior.

El teclado en pantalla escribe por ti, exactamente como si pulsaras las teclas. Sus grupos cubren todo el lenguaje: `123` dígitos y operadores, `trig`, `ƒ` funciones, `nΣ` números y estadística, `data` matrices, listas y cadenas (el grupo que escribe `[[1, 2], [3, 4]]`, `{1, 2, 3}` y `"text"`), `0x` conversiones y bases, `dist` familias de regresión y distribución, `$` finanzas, `π∇` constantes y comandos de gráfica, y `☉` astronomía (el único grupo que se desplaza). Cada función de esta guía está en alguna tecla. Activa **key hints** (el botón **?**) para rotular cada tecla, o descansa sobre una para leer qué hace.

El menú **Ajustes** (el icono de engranaje, o **☰ → Ajustes** en el teléfono) tiene tres grupos. **Tema** y **Idioma** hacen lo que dicen sus nombres. **Resultados** define cómo se muestran las respuestas: fracciones exactas (activadas por defecto, así `1 / 3` se muestra como `1/3`), la notación (Auto, científica o de ingeniería) y los separadores de miles. Son solo ajustes de visualización; los valores siguen siendo números normales.

### 2.3 Historial

Cada cálculo se añade a la lista de historial debajo del resultado, para que
puedas desplazarte hacia atrás y ver lo que hiciste. Las entradas más
recientes aparecen arriba, y el icono de la papelera a la izquierda del título
**Historial** la vacía (en el terminal, Ctrl+L o una pulsación en el
mismo icono). El historial se conserva mientras la página está
abierta. Ejecutar de nuevo la misma línea seguida no añade una segunda
copia, y la lista conserva las 1.000 líneas más recientes. Para vaciarlo
desde el teclado en cualquier superficie, escribe `clear history`; tus
funciones, constantes y variables se quedan (eso es lo que `reset` olvida,
y `reset` conserva el historial).

Cada entrada queda entre reglas finas: una expresión de una línea es una fila, y un script de varias líneas es una entrada que muestra todas sus líneas. Haz clic en una entrada para volver a cargarla en el campo de entrada y ejecutarla de nuevo.

Con el campo de entrada vacío, las teclas de flecha recorren el historial:
**↓** carga la entrada más reciente, **↓** de nuevo la anterior, y **↑**
retrocede hacia la más reciente. La fila resaltada de la lista muestra
dónde estás, y **↑** desde la entrada más reciente vacía el campo. El
recorrido termina en cuanto editas el texto, y las flechas vuelven a
mover el cursor.

### 2.4 Gráficas

Escribe `graph` seguido de una expresión y pulsa **Intro**:

```epher
graph x ^ 2
```

epher dibuja la curva y = f(x) desde x = −10 hasta x = 10 debajo del
campo de entrada, sobre una cuadrícula con ejes etiquetados. Puedes
graficar cualquier expresión, incluidas tus propias funciones:

```epher
def f(x) = x ^ 3
graph f(x)
```

Cada línea `graph` añade otra curva al mismo gráfico, cada una con su
propio color. Las curvas son todas sólidas, y la leyenda y las
etiquetas son las que las distinguen sin color.
`graph clear` vacía el gráfico, y un botón **Clear graph** en la parte
superior del panel de la gráfica hace lo mismo para curvas y superficies 3D
a la vez. La TUI mantiene el comando en su menú **Graph**.

Arriba del panel de gráficas, junto a **Clear graph**, **Copy SVG** y
**Save PNG**, la barra de herramientas permite ocultar la lista de puntos de interés y
los puntos destacados dibujados en la propia gráfica. Justo encima de
cada gráfica hay una franja de deslizadores con icono, las palabras en
su tooltip: grosor de línea (0 a 4 en pasos de 0.1 para curvas 2D, 0 a
0.4 en pasos de 0.05 para gráficas 3D, con 0.2 por defecto - solo se
muestra el del tipo en pantalla, y cada tipo recuerda su propio valor),
además del zoom en cada gráfica y, en 3D y el sistema solar, la
velocidad de giro horizontal y vertical. Pulsar el icono de un
deslizador lo restablece a su valor por defecto. Cada entrada de la
leyenda tiene una casilla, marcada por defecto: desmarcarla oculta una
curva, una superficie 3D, una curva espacial o un planeta de la gráfica,
de sus puntos de interés y de la exportación SVG (el Sol es la única
entrada sin casilla: siempre se muestra).

```epher
graph x ^ 2
graph x ^ 3
```

Los puntos donde la expresión no tiene valor (una división por cero, por
ejemplo) se omiten, dejando un hueco en la curva. Un salto que en
realidad es una asíntota vertical nunca se dibuja como línea conectora.

#### 2.4.1 Qué puedes representar

Un dominio a tu elección:

```epher
graph sin(x) from 0 to 2*pi
```

Curvas paramétricas (t va de 0 a 2π):

```epher
graph param 2*cos(t), 3*sin(t)
```

Curvas polares:

```epher
graph polar 1 + cos(theta)
```

Regiones: `y <` sombrea el área bajo la curva, `y >` sombrea la de encima:

```epher
graph y < x ^ 2
```
#### 2.4.2 Leer la gráfica

**Seguimiento:** mueve el puntero sobre la gráfica, o enfócala y pulsa
las teclas de flecha. Se marca el punto más cercano de una curva, con
sus coordenadas mostradas debajo de la gráfica.

**Puntos de interés:** tras cada comando graph, epher encuentra las
raíces y los máximos y mínimos de cada curva y las intersecciones entre
curvas, los marca en la gráfica y los lista debajo de ella:

```text
root (-1, 0)   minimum (0, 0)   root (1, 0)
```

**Tablas:** el comando `table` imprime una tabla de valores (las filas
donde la expresión no tiene valor quedan en blanco):

Una cláusula opcional `derivative <expresión>` añade una tercera
columna, la derivada numérica de esa expresión en cada x:

```epher
table x ^ 2 from -2 to 2 points 5 derivative x ^ 2
```

```text
         x           y          y'
        -2           4          -4
        -1           1          -2
         0           0           0
         1           1           2
         2           4           4
```

Las celdas de la tabla siguen los ajustes de resultados: con las
fracciones exactas activadas (por defecto), un valor que es una
fracción simple se muestra como tal, `table x / 3 from 0 to 1
points 4` lista `1/3` en lugar de `0.333`.
```epher
table x ^ 2 from -2 to 2 points 5
```

```text
         x           y
        -2           4
        -1           1
         0           0
         1           1
         2           4
```

Dos cláusulas más cubren el resto del trabajo. `values <lista>` toma la columna x de una lista de datos en lugar de una malla uniforme: dale tus datos y velo transformado:

```epher
d = {1, 2, 3, 4, 5}
table x ^ 2 values d
```

```text
         x           y
         1           1
         2           4
         3           9
         4          16
         5          25
```

Y `exact` / `approx` fuerzan la visualización de las celdas para una tabla: `exact` muestra fracciones simples donde quepan, `approx` muestra decimales; cada uno anula los ajustes de resultados para ese único comando.

#### 2.4.3 Deslizadores y exportación

Define una constante, úsala en una gráfica y aparece un deslizador debajo
de la gráfica. Arrástralo (o muévelo con las teclas de flecha) y cada
curva se redibuja:

```epher
const a = 1
graph a * x ^ 2
```

Toda gráfica se acerca de la misma manera: gira la rueda del ratón sobre ella (o haz un pellizco en una pantalla táctil) para acercar y alejar, y el deslizador de zoom sobre la gráfica te acompaña. Las gráficas de datos (punto de dispersión, histograma y diagrama de caja) se acercan exactamente como las curvas.

**Copiar SVG** copia la gráfica actual como imagen SVG autónoma para
pegarla en documentos: los colores van incluidos y el fondo es
transparente, así que queda bien en cualquier página, diapositiva o
documento. **Guardar PNG** guarda la misma imagen como mapa de bits al doble de su tamaño, así las curvas quedan nítidas, con el mismo fondo transparente; la aplicación de escritorio pregunta dónde guardarla y la del navegador la guarda en tus descargas (o pregunta, donde el navegador lo ofrece). Las filas de deslizadores y las constantes animadas están
directamente debajo de la gráfica, sobre la lista de puntos de interés. Un deslizador animado es un control real: agarra su indicador y arrástralo a un nuevo valor (agarrarlo detiene primero la animación), o muévelo con las teclas de flecha mientras está enfocado.

#### 2.4.4 Superficies 3D

`graph3d` dibuja una superficie z = f(x, y) sobre un dominio cuadrado
(de −5 a 5, o tu `from a to b`):

```epher
graph3d x ^ 2 - y ^ 2
```

Las líneas de malla más cercanas a ti se dibujan más marcadas, para que
la forma se lea en profundidad. Varias líneas `graph3d` se superponen,
como las curvas, y `graph3d clear` vacía la gráfica. Gira la vista
arrastrando, o enfoca la gráfica y usa las teclas de flecha. La interfaz
de terminal dibuja la misma superficie como una malla alámbrica ASCII,
girándola con las teclas de flecha.

Las curvas espaciales se trazan con `param`: `graph3d param cos(t), sin(t), t` dibuja una hélice sobre el rango de t que des (`from 0 to 6.28318`), o de 0 a 2pi por defecto. Mismo panel, misma rotación, zoom y animación.
#### 2.4.5 Animación

Cada deslizador tiene un botón de reproducción. Avanza su constante a lo
largo del rango del deslizador y da la vuelta: el indicador recorre toda
la pista y vuelve al principio al llegar al final. Es la
forma estándar en que animan las calculadoras: animas un parámetro y todo
lo que lo usa se mueve. Pulsa el
botón de nuevo para pausar.

Una variable de "tiempo" no es más que una constante que animas:

```epher
const t = 0
graph sin(x - t)
```

Al reproducir el deslizador de t, la onda se desplaza. Las superficies 3D
se animan igual. Define una constante primero y luego reproduce su
deslizador:

```epher
const a = 1
graph3d sin(a * (x ^ 2 + y ^ 2)) from -3 to 3
```

En la interfaz de terminal, la barra espaciadora
inicia y detiene la animación.

### 2.5 Instalarla y usarla sin conexión

La aplicación web es una *progressive web app*: después de una visita
funciona completamente sin conexión y puedes instalarla como una app normal.

- **Chrome, Edge o Android:** haz clic en el icono de instalar de la barra
  de direcciones (o *Instalar aplicación* en el menú del navegador) y
  confirma.
- **iPhone / iPad (Safari):** toca **Compartir** → **Añadir a pantalla de
  inicio**.
- **Otros navegadores:** busca *Instalar* o *Añadir a pantalla de inicio*
  en el menú.

Una vez instalada, ábrela desde tu pantalla de inicio o lista de apps. Se
abre al instante, incluso sin conexión a internet.

### 2.6 Lo que la aplicación web no hace

La aplicación web conserva tu trabajo en la sesión actual: evalúa
expresiones, las grafica (sección 2.4) y mantiene un historial. Los
comandos **save**, **save script** y **language** funcionan en las
versiones de escritorio, línea de comandos y terminal (capítulos 3, 4 y
5). En la aplicación web responden con una nota de que guardar funciona
allí. Tu actividad reciente se
recuerda: el historial, tus variables y funciones y la última respuesta
sobreviven al cerrar la aplicación, guardados solo en este navegador.

## 3. La aplicación de escritorio

La aplicación de escritorio es una ventana normal alrededor de la misma
aplicación web. Todo lo del capítulo 2 se aplica; la diferencia está solo en
cómo la instalas y la abres.

### 3.1 Instalación

Descarga un instalador para tu sistema desde el sitio web de epher:

- **Windows:** ejecuta `epher-windows-x86_64.exe`. El instalador pone `epher`
  en tu PATH. Abre una ventana nueva de CMD o PowerShell y `epher "2 + 2"`
  funciona. Como la compilación no está firmada, elige *Más información* →
  *Ejecutar de todas formas* en el primer arranque.
- **macOS:** abre `epher-macos-aarch64.dmg` y arrastra epher a Aplicaciones.
  Como la compilación no está firmada, macOS puede bloquear el primer
  arranque: permite la app mediante *Abrir igualmente* en Ajustes →
  *Privacidad y seguridad*.
- **Linux (Debian/Ubuntu):** el paquete `.deb`

```sh
sudo apt install ./epher-linux-x86_64.deb
```

- **Linux (Fedora/RHEL):** el paquete `.rpm`

```sh
sudo dnf install ./epher-linux-x86_64.rpm
```

- **Linux (cualquier distro, incluida Arch):** el AppImage. Hazlo ejecutable
  y ejecútalo:

```sh
chmod +x epher-linux-x86_64.AppImage
./epher-linux-x86_64.AppImage
```

**O instala desde un repositorio o tienda**: las actualizaciones llegan
con tu gestor de paquetes. En Debian/Ubuntu:

```sh
curl -fsSL https://epher.org/apt/KEY.gpg | sudo tee /etc/apt/keyrings/epher.gpg >/dev/null
curl -fsSL https://epher.org/epher.sources | sudo tee /etc/apt/sources.list.d/epher.sources >/dev/null
sudo apt update && sudo apt install epher
```

En Fedora:

```sh
curl -fsSL https://epher.org/epher.repo | sudo tee /etc/yum.repos.d/epher.repo >/dev/null
sudo dnf install epher
```

Hay compilaciones ARM64 del `.deb`, el `.rpm` y el AppImage en la página de descargas.

Cada instalador contiene *todo* epher: la aplicación de escritorio, la línea
de comandos (capítulo 4) y la interfaz de terminal (capítulo 5), como el
único comando `epher`. En Linux, el paquete instala `epher` en `/usr/bin`.

### 3.2 Uso

Inicia epher como cualquier otra aplicación. Obtienes una ventana con la misma
interfaz que la aplicación web: escribe una expresión, pulsa **Intro** o
haz clic en **=**, y lee el resultado. Las gráficas también funcionan aquí.
`graph x ^ 2` dibuja en la ventana (capítulo 2.4). La ventana se puede
redimensionar libremente. La barra de menús incluye **Help → In-app user guide**, la
misma guía que esta página, con ejemplos que se cargan al tocarlos.

También puedes abrirla desde una terminal: un `epher` sin argumentos (o
`epher gui`) inicia la aplicación de escritorio. En macOS, usa el botón
**Install the epher command** dentro de la app para poner `epher` en el PATH
de tu terminal.

### 3.3 Almacenamiento: un mismo almacén con la CLI y la TUI

La aplicación de escritorio comparte su almacenamiento con las versiones
de línea de comandos y terminal. Funciones, constantes, scripts, historial y la
preferencia de idioma viven en un solo lugar, `~/.epher` en tu equipo (o
`EPHER_STORE_DIR`, capítulo 4.6), y todo lo guardado en una versión está
disponible en las demás:

```text
def area(w, h) = w * h
save area
```

Define `area` en la aplicación de escritorio, `save` la, cierra la
ventana. Luego abre la CLI y `area(3, 4)` simplemente funciona. También
funciona al revés: las funciones y scripts guardados en la CLI o la TUI ya
están ahí cuando se abre la ventana de escritorio, incluidas las variables
definidas por scripts guardados. Los comandos `save`, `save script` y
`language` del capítulo 4 funcionan exactamente igual aquí.

Los comandos que escribes en la CLI, el REPL, la TUI o la aplicación
de escritorio se guardan todos en el mismo historial, y la sesión
también viaja: las variables que asignas y el valor `ans` te siguen
de una versión a la siguiente. El almacenamiento compartido es en vivo:
con dos versiones abiertas a la vez, un cambio en una se refleja al
instante en la otra (la aplicación de escritorio y la TUI observan el
almacenamiento y se refrescan solas).

> La aplicación web en el navegador es la única versión que no usa este
> almacenamiento: cada sesión vive aparte (capítulo 2.6).

## 4. La línea de comandos (CLI)

La CLI es el lado de texto del mismo programa `epher` que la aplicación de
escritorio. Tiene tres modos: evaluación de un solo uso, scripts por tubería
y una sesión interactiva para trabajos más largos.

Para obtener ayuda en cualquier momento, ejecuta `epher --help` (todos
los comandos, con ejemplos) o `epher help` (el manual completo; en los
paquetes de Linux es la página `man epher`).

Cada instalador lleva consigo toda la colección de scripts - los mismos
que explora la página de Scripts del sitio web - y los instala junto al
programa. Los comandos de terminal que puedes copiar en el sitio web, en
el README de los scripts y aquí abajo apuntan todos a esa carpeta
instalada, así que funcionan en cuanto epher está instalado:

```sh
# Debian, Ubuntu, Fedora (deb, rpm)
epher /usr/lib/epher/scripts/astronomy/moon/full-moons.epher

# Windows (PowerShell)
epher "$env:LOCALAPPDATA\epher\scripts\astronomy\moon\full-moons.epher"

# macOS
epher /Applications/epher.app/Contents/Resources/scripts/astronomy/moon/full-moons.epher
```

### 4.1 Cálculos de un solo uso

Pasa la expresión como argumento:

```sh
epher "2 + 3 * 4"
```

```text
14
```

Puedes hacer cualquier cosa del capítulo 1 que sea una sola expresión:

```sh
epher "if 3 > 2 then 10 else 20"
```

```text
10
```

Una expresión que empieza con un signo menos funciona directamente:

```sh
epher "-2 + 5"
```

```text
3
```

El modo de un solo uso es para scripts, desde una sola expresión hasta un
programa completo. El valor de cada instrucción se imprime en su propia
línea:

```sh
epher "x = 10; x + 5"
```

```text
10
15
```

Las instrucciones unidas con saltos de línea funcionan igual dentro del
argumento. Todo lo del capítulo 1 está disponible: variables, funciones,
bucles, todo. Las líneas comparten una sesión, como un script por
tubería (sección 4.2).

### 4.2 Scripts por tubería

`epher -` lee expresiones de la entrada estándar, línea a línea, como se
usan los lenguajes de script en las tuberías:

```sh
# Linux and macOS (bash, zsh)
printf "x = 3\nx * 10\n" | epher -

# Windows PowerShell
"x = 3`nx * 10" | epher -
```

```text
= 3
= 30
```

Todo lo del capítulo 1 funciona, y las líneas comparten una sesión: una
función definida en una línea temprana está disponible después, y `save`
escribe en el mismo almacén de siempre. Los errores se imprimen y el script
sigue. Una línea puede unir varias instrucciones con `;`. Los saltos de
línea y `;` significan lo mismo en todas partes de epher.


Un archivo funciona igual: `epher plots/sine.epher` ejecuta cada línea del archivo en orden y muestra cada resultado. El argumento se trata como archivo cuando nombra un archivo existente y contiene un `.`, `/` o `\`, así que `epher x` sigue evaluando el nombre `x`. Da a los archivos de script el tipo de archivo `.epher`: es la clase de archivo que la extensión del editor de epher abre con respuestas en vivo (capítulo 6), y todos los scripts que vienen con epher lo usan.
### 4.3 La sesión interactiva (REPL)

Iníciala con `epher repl`:

```sh
epher repl
```

> Un `epher` sin argumentos abre la aplicación de escritorio (capítulo 3).

epher muestra su prompt y espera:

```text
epher>
```

Ahora escribe cualquier cosa del capítulo 1, una línea cada vez. Las
variables conservan sus valores entre líneas:

```text
epher> x = 5
= 5
epher> x ^ 2
= 25
```

El prompt se edita como una shell: las flechas izquierda y derecha se
mueven dentro de la línea, arriba y abajo recorren las líneas
anteriores (las sesiones comparten un historial: las líneas de ayer
están a un pulso de flecha arriba, cada línea se recupera como la
expresión que escribiste, lista para editar y volver a ejecutar), Ctrl-C
abandona la línea actual para un prompt nuevo, Ctrl-L vacía el historial,
y Ctrl-D termina la sesión.

El comando `table` (sección 2.4.2) también imprime aquí una tabla de
valores:

```text
epher> table x ^ 2 from -2 to 2 points 5
         x           y
        -2           4
        -1           1
         0           0
         1           1
         2           4
```

Las líneas `graph` también funcionan aquí: las curvas se acumulan entre
líneas, y `graph save plot.svg` escribe la misma imagen SVG que produce
el botón **Copiar SVG** de la aplicación web. `graph3d
save archivo.svg` guarda una superficie 3D igualmente. Las mismas líneas
valen en la evaluación única y en scripts entubados:
`epher "graph sin(x); graph save plot.svg"` es una gráfica completa en
un solo comando.

Cada respuesta se muestra como `= resultado`. Para salir, escribe `quit` (o
`exit`):

```text
epher> quit
```

Tu historial se recuerda: la próxima vez que ejecutes `epher repl`, las
líneas de la sesión anterior siguen ahí. `clear history` lo vacía (Ctrl-L
hace lo mismo) sin tocar tus funciones, constantes o variables guardadas.


La orden `load` ejecuta un script (una ruta de archivo o el nombre de un script guardado con `save script`) línea a línea, exactamente como si lo hubieras escrito tú:

```text
epher> load plots/sine.epher
epher> load my_setup
```
### 4.4 Guardar funciones, constantes y scripts

Define una función y luego guárdala:

```text
epher> def fib(n) = if n <= 1 then n else fib(n - 1) + fib(n - 2)
epher> save fib
saved fib
```

El comando `save fib` guarda la función en el disco. La próxima vez que
inicies la sesión, `fib` ya está definida:

```text
epher> fib(10)
= 55
```

Las constantes se guardan igual: `save` con el nombre de la constante:

```text
epher> const tax = 0.2
epher> save tax
saved tax
```

Para guardar un script completo (la última línea que escribiste) usa
`save script`:

```text
epher> x = 0; while x < 5 do x = x + 1; x
= 5
epher> save script count_to_five
saved script count_to_five
```

Los scripts guardados se ejecutan automáticamente cuando epher arranca, así
que todo lo que definen está listo para ti.


También puedes cargar un script guardado cuando quieras con `load count_to_five`, o conservarlo como archivo plano y ejecutar `load count_to_five.epher`; `epher count_to_five.epher` lo ejecuta directamente desde la línea de órdenes (sección 4.2).
### 4.5 Cambiar el idioma de la interfaz

El idioma de la interfaz se elige entre los idiomas configurados en tu
dispositivo. Para cambiarlo, escribe `language` seguido de uno de: `en`,
`zh-CN`, `hi`, `es`, `fr`, `ar`, `de`, `pt`:

```text
epher> language fr
language set to fr
```

La elección se recuerda para la próxima vez. Nota: el idioma que *escribes*
, el lenguaje de las expresiones, es siempre el mismo, en cualquier idioma
de la interfaz.

### 4.6 Dónde viven tus datos

Las funciones, scripts, historial y tu elección de idioma se guardan en una
carpeta de tu ordenador:

```text
~/.epher
```

Borra esa carpeta para empezar completamente de cero. Para usar otra
ubicación, define la variable de entorno `EPHER_STORE_DIR` antes de iniciar
epher:

```sh
EPHER_STORE_DIR=/tmp/my-epher epher repl
```

## 5. La interfaz de terminal (TUI)

La TUI es una versión a pantalla completa de la sesión interactiva, dentro
de tu terminal. Forma parte del mismo programa `epher`. Iníciala con:

```sh
epher tui
```

### 5.1 La pantalla

La pantalla está dividida en paneles:

- **Expresión**: el campo de entrada (arriba). Shift+Enter empieza una
  nueva línea; las teclas de flecha o un clic del ratón mueven el cursor
  dentro del texto.
- El **resultado** actual justo debajo.
- **Historial**: cada línea que escribiste, con su respuesta.
- **Gráfica**: la gráfica del comando `graph` (abajo).
- Una línea de pistas muestra los atajos de teclado.

### 5.2 Teclas

| Tecla | Acción |
|---|---|
| Escribir | añadir a la expresión en el cursor |
| **Intro** | evaluar todo el script (una entrada multilínea se ejecuta como un elemento del historial) |
| **Shift+Enter** | empezar una nueva línea |
| **← → ↑ ↓** | mover el cursor dentro del texto; con la entrada vacía, **↓** recupera la línea del historial más reciente y **↑ ↓** recorren luego la lista (la fila resaltada muestra dónde estás; **↑** desde la más reciente vacía la entrada) |
| **Esc** | borrar la línea de entrada |
| **F1** | describir la función bajo el cursor (en la línea de resultado) |
| **Ctrl+C** | salir |
| **q** | salir (cuando la entrada está vacía) |
| **← →** / **Mayús+↑ ↓** | girar la vista 3D (cuando la entrada está vacía) |
| **Espacio** | iniciar/detener la animación (cuando la entrada está vacía) |
| **F9** | abrir los menús (File, Edit, Graph, Settings, Help) |
| **Tab** | enfocar el teclado siempre visible (o el historial, desde el teclado); cambiar de grupo (**Esc** vuelve a escribir) |
| **Ratón** | pulse menús y elementos de menú, celdas y pestañas del teclado, líneas del historial (carga la expresión); arrastre el panel de gráficas para orbitar (3D) o desplazar (2D), la rueda hace zoom y un doble clic restablece la vista |
| **Ctrl+L** | borrar el historial |

El menú **Ayuda** abre la guía integrada, la ayuda de teclas del teclado y un explorador de constantes: las constantes agrupadas, las flechas eligen una fila, **Intro** inserta su nombre en la expresión en el cursor y **Esc** cierra.

Los grupos del teclado contienen todas las funciones, constantes y
comandos que admite el lenguaje, en el orden de pestañas del teclado web:
**trig**, **fn**, **num**, **data**, **dist**, **fin**, **0x**,
**var** y **astro** (el grupo de dígitos es **123**). El grupo 0x contiene las conversiones exactas y de base
(`frac`, `dec`, `big`, `bin`, `oct`, `hex`) y el factorial `!`.
Las flechas mueven el resaltado, **Intro** inserta el token y **Tab**
cambia de grupo. Un operador al principio de una línea vacía (o insertado desde el teclado) añade `ans` antes, así la línea continúa desde la respuesta anterior.

El menú **Ajustes** ofrece las mismas opciones de visualización de resultados que la aplicación web (fracciones exactas, notación, separadores de miles), junto a las filas de tema e idioma.

### 5.3 Gráficas

Escribe `graph` seguido de una expresión y pulsa **Intro**:

```epher
graph x ^ 2
```

epher muestrea la curva de x = −10 a x = 10 y la dibuja como una gráfica
ASCII en el panel Graph; la leyenda sobre la gráfica nombra lo que se
representa.

`graph clear` vacía la gráfica, y el menú **Graph** hace lo mismo; el menú
**Help** abre esta guía dentro de la TUI (las teclas de flecha desplazan,
**Esc** cierra). El menú **Settings** puede ocultar los puntos de interés
que se listan bajo la gráfica.

Puedes graficar cualquier expresión, incluidas tus propias funciones.
Primero define una y luego grafícala:

```epher
def f(x) = x ^ 3
graph f(x)
```

Cada línea `graph` añade una curva a la gráfica, dibujada con su propio
símbolo (`o`, `x`, `+`, `*`); `graph clear` vacía la gráfica. Se aplica
la misma gramática que en la aplicación web: un dominio
(`graph sin(x) from 0 to 2*pi`), curvas paramétricas
(`graph param 2*cos(t), 3*sin(t)`), curvas polares
(`graph polar 1 + cos(theta)`) y regiones (`graph y < x ^ 2` sombrea el
área bajo la curva).

Los puntos donde la expresión no tiene valor (por ejemplo división entre
cero) simplemente se omiten, dejando un hueco en la gráfica. Tras cada
comando graph, la TUI lista los puntos de interés (raíces, máximos y
mínimos e intersecciones) bajo la gráfica. El comando `table`
(sección 2.4.2) también funciona aquí.

`graph3d x ^ 2 - y ^ 2` dibuja una superficie 3D como una malla alámbrica
ASCII. Gírala con ← → (y Mayús+↑ ↓ para la inclinación) mientras la
entrada esté vacía, y pulsa la barra espaciadora para animar una
constante con deslizador (sección 2.4.5). La línea de ayuda inferior
muestra los avisos de giro y espacio solo mientras haya una superficie 3D
o una curva animable, y el aviso de historial cuando la entrada esté
vacía y el historial tenga una línea.

`graph save plot.svg` escribe la gráfica actual como la misma imagen SVG
que produce el botón **Copiar SVG** de la aplicación web; `graph3d
save archivo.svg` guarda la malla 3D desde el ángulo en que la estás
viendo.

### 5.4 Guardar y persistencia

La TUI comparte su almacenamiento con la CLI: todo lo guardado en una está
disponible en la otra. Las funciones, scripts, historial y preferencia de
idioma viven en `~/.epher` (capítulo 4.6), y los mismos comandos `save`,
`save script` y `language` funcionan aquí.

## 6. En tu editor y en tus notas

La extensión de epher lleva el lenguaje al editor en el que ya escribes: VS Code, VSCodium, Cursor, los IDE de JetBrains, Visual Studio, Neovim, Vim, Emacs, Sublime Text, Zed, Eclipse y la aplicación de notas Obsidian. Escribes un script en un archivo y la respuesta de cada sentencia aparece al lado mientras escribes. No hay que instalar epher ni pulsar nada primero: el editor es la calculadora.

### 6.1 Qué es

Instala la extensión (siguiente sección) y abre un archivo cuyo nombre termine en `.epher`, por ejemplo `triangle.epher`. Esa terminación es el *tipo de archivo*, y es así como el editor sabe que el archivo es epher. Escribe cualquier cosa del capítulo 1, línea a línea, y las respuestas van apareciendo:

```epher
a = 3
b = 4
sqrt(a ^ 2 + b ^ 2)
```

```text
3
4
5
```


epher escribe cada una de estas tres respuestas al final de su propia línea: `= 3` tras la primera, `= 4` tras la segunda, `= 5` tras la tercera. Cinco cosas trabajan mientras escribes:

- **Respuestas junto a las líneas.** El valor de cada sentencia queda al final de la línea que lo produjo, y cambia en cuanto cambia la línea.
- **Errores subrayados.** Un error de sintaxis se subraya en el token exacto, y un cálculo equivocado muestra el mismo mensaje que muestra la calculadora (sección 1.16).
- **Firma al pasar el puntero.** Detente sobre un nombre para ver qué espera: una función o constante incorporada muestra su firma y una breve descripción, tu propia función muestra su definición y tu propia constante su valor actual.
- **Autocompletado y fragmentos.** Mientras escribes un nombre, una lista ofrece las funciones y constantes incorporadas, tus propias definiciones, las palabras clave y fragmentos para las formas habituales: `def`, `for`, `if`, `while`, `solve`, una lista, una matriz.
- **Unidades coloreadas como unidades.** En `2 m` la `m` es una unidad, no una variable, y se colorea así.

### 6.2 Instalación

Instala la extensión para tu editor como instalas cualquier extensión. Los editores caen en tres grupos, según de dónde viene el motor:

| Editores | Qué instalas | Después |
|---|---|---|
| VS Code, VSCodium, Cursor, Visual Studio, Obsidian | La extensión o el plugin, desde su mercado o directorio | Nada: el motor va dentro de la extensión y funciona sin conexión |
| IDE de JetBrains, Sublime Text, Zed | La extensión, de la forma en que tu editor instala extensiones | La extensión descarga el servidor de lenguaje una vez, la primera vez que abres un archivo epher; después todo es local |
| Neovim, Vim, Emacs, Eclipse | El servidor de lenguaje, `epher-lsp`, una vez, y luego la configuración preparada | Diagnósticos, respuestas, hover y autocompletado llegan solos |

El *servidor de lenguaje* es el pequeño programa que entiende epher; la extensión es su ventana en el editor. Las instrucciones paso a paso de cada editor, en todos los idiomas, están en la página IDE del sitio web:

```text
https://epher.org/ide.html
```


### 6.3 Escribir un archivo de script

Un archivo `.epher` es un script (sección 1.13): sus sentencias se ejecutan una tras otra desde el principio, y los saltos de línea y `;` significan lo mismo que en la calculadora. Tres cosas cambian respecto al campo de entrada de la calculadora.

**Todo el archivo es un script, y vuelve a ejecutarse con cada cambio.** Añade una línea y todas las respuestas del archivo se actualizan, porque epher ejecuta el archivo de nuevo desde el principio. Un nombre definido en la línea 3 se conoce en la línea 30, y nunca antes de la línea 3:

```epher
def hyp(a, b) = sqrt(a ^ 2 + b ^ 2)
hyp(3, 4)
hyp(5, 12)
```

```text
5
13
```


**Un archivo se basta a sí mismo.** Empieza con el lienzo limpio: las funciones, constantes y variables que guardaste en la calculadora no están en él, y nada de lo que escribes en un archivo se guarda en la calculadora (la sección 6.6 explica por qué). Todo lo que un archivo necesita, debe definirlo él mismo.

**Los comentarios y el formato son tuyos.** Toma notas como muestra la sección 1.13, con `//` o `#` hasta el final de la línea, o `/* ... */` alrededor de un bloque que puede ocupar varias líneas. Un cuerpo `do ... end` también puede ocupar varias líneas, y puedes sangrarlo como quieras: epher lee la estructura, no los espacios.

### 6.4 Ejecutar el script completo

La respuesta junto a una línea es corta: un valor. Una respuesta larga, una tabla, una gráfica o toda la transcripción pertenecen al **panel de resultados**, y el panel se abre cuando ejecutas el script. Ejecuta un cuadro de préstamo como el de la sección 1.31 y una lista de siete saldos aparece junto a una sola línea:

```epher
// a 1,000 loan at 1% a month over a year: the balance after each payment
for k in 0 to 6 do amort(1000, 0.01, 12, k)
```

```text
{1000, 921.151211322, 841.513934757, 761.080285426, 679.842299602, 597.791933919, 514.92106458}
```


Ejecutar es un solo comando en cada editor:

| Editores | Cómo ejecutar |
|---|---|
| VS Code, VSCodium, Cursor | **Ejecutar script** sobre la primera línea (el icono de reproducción), **Ctrl+Enter** (**Cmd+Enter** en macOS), **F5** o la paleta de comandos |
| IDE de JetBrains, Visual Studio | El menú **Tools** y luego **Run Epher Script** |
| Neovim, Vim | `:EpherRun` |
| Emacs, Sublime Text | `C-c C-c` en Emacs; **LSP-epher: Run Script** en la paleta de comandos de Sublime Text |
| Zed | La tarea `epher: run current file`, que necesita el comando `epher` (capítulo 4) en tu PATH |
| Eclipse | Aún sin comando de ejecución; las respuestas junto a las líneas funcionan igualmente |

El panel muestra la transcripción como la muestra el panel de resultados de la calculadora (capítulo 2.2): las líneas de preparación atenuadas, la respuesta resaltada, las matrices como cuadrículas y cada error en la línea que lo causó. Elige un resultado para saltar a su línea. Cada gráfica que dibuja el script se dibuja en el panel como una imagen: curvas, superficies 3D, gráficos de datos y el sistema solar. En VS Code, los IDE de JetBrains y Visual Studio las gráficas se dibujan dentro del panel; en Neovim, Vim, Emacs y Sublime Text cada gráfica se escribe como archivo SVG y se abre con el visor de imágenes de tu sistema.

F5 en VS Code es solo otra forma de ejecutar: epher no tiene nada que pausar ni recorrer paso a paso, así que no hay puntos de interrupción.

### 6.5 Bloques de código epher en notas markdown

Markdown es el formato de texto plano de los archivos README, las wikis y las aplicaciones de notas como Obsidian: un archivo `.md`. En markdown marcas un bloque como código con una *valla* (fence), tres acentos graves en su propia línea antes y después, y la palabra que sigue a la primera valla nombra el lenguaje. Un *bloque de código epher* es una valla cuya palabra es `epher`, y en el editor recibe todo lo que recibe un archivo `.epher`, dentro de la nota:

````markdown
# A note on circles

The area of a circle of radius 3:

```epher
pi * 3 ^ 2
```
````


El bloque se colorea como epher, un error se subraya en su token y `= 28.2743338823` aparece al final de la línea.

**Todos los bloques de código epher de un archivo son un solo script.** epher los lee en orden desde el principio, como si la prosa no estuviera ahí. Así, un bloque posterior puede usar un nombre que definió un bloque anterior, y así es como fluye una nota:

````markdown
```epher
radius = 5
```

The circumference is two pi times the radius:

```epher
2 * pi * radius
```
````


El primer bloque muestra `= 5` y el segundo `= 31.4159265359`.

**Ejecutar una nota.** Ejecuta el archivo como ejecutas un script (sección anterior). Cada bloque se ejecuta, en orden, y el panel de resultados lista cada respuesta con la línea de la nota de la que procede, así que un error apunta a la línea que lo causó.

Los bloques de código epher funcionan en cuanto abres el archivo en VS Code, VSCodium, Cursor, los IDE de JetBrains, Visual Studio, Neovim y Eclipse. En Vim, Sublime Text y Emacs activas markdown primero (una línea; la página IDE lo muestra). Zed no puede adjuntar el lenguaje a archivos markdown, así que allí los bloques siguen siendo bloques de código corrientes.

**Obsidian.** La aplicación de notas Obsidian tiene su propio plugin de epher, y no necesita ningún comando de ejecución. En la vista de lectura, cada bloque de código epher muestra sus valores junto a sus sentencias y dibuja sus gráficas bajo la línea que las produjo, y un error apunta a su línea. Funciona también en teléfonos y tabletas, porque el motor va dentro del plugin. Instálalo desde los plugins de la comunidad de Obsidian: busca epher.

### 6.6 Lo que el editor no hace

- **No ve tu trabajo guardado.** Cada archivo, y cada nota, empieza con el lienzo limpio: las funciones, constantes y scripts que guardaste en la calculadora (capítulos 3 a 5) no están disponibles en el editor. Y nada va en el otro sentido: `save`, `save script`, `language` y `theme` escritos en un archivo se saltan sin mensaje, y una ejecución no se añade al historial de la calculadora. Todo lo que un script necesita, debe definirlo él mismo; entonces se ejecuta igual en el editor, en la calculadora y desde la línea de comandos.
- **No recorre un script paso a paso.** No hay puntos de interrupción, porque no hay nada que pausar.
- **Una nota se ejecuta entera.** No hay forma de ejecutar un solo bloque de código, y `epher note.md` no ejecuta los bloques desde la línea de comandos.
- **Zed no tiene funciones de markdown.** Los bloques de código epher de una nota son bloques de código corrientes allí, y ejecutar un archivo `.epher` usa el comando `epher`, que la tarea de ejecución de Zed necesita en tu PATH.

## 7. Tus datos y privacidad

- El **programa epher instalado** (aplicación de escritorio, CLI y TUI)
  guarda funciones, scripts, historial y la elección de idioma localmente en
  `~/.epher` (o `EPHER_STORE_DIR`). Nada sale de tu equipo.
- La **aplicación web** no guarda nada en disco: el historial dura solo
  mientras la página está abierta. La aplicación web puede funcionar sin
  conexión porque la propia página la guarda tu navegador.
- La **extensión del editor y el plugin de Obsidian** calculan en tu
  dispositivo y no envían nada. Los IDE de JetBrains, Sublime Text y Zed
  descargan el servidor de lenguaje desde las versiones de epher en GitHub
  una vez, la primera vez que abres un archivo epher; después todo es local.
  Los demás llevan el motor dentro de la extensión, o usan el servidor que
  instalaste tú.

Las seis versiones ejecutan el cálculo íntegramente en tu dispositivo.
Nada se envía a ningún sitio.

