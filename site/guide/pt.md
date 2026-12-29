# Guia de utilizador do epher

Bem-vindo! O epher é uma calculadora programável e com scripts. A linguagem
que executa também se chama epher, e é a mesma em todo o lado: na
calculadora, na linha de comandos, no seu editor de código e dentro de uma
nota markdown. Pode usá-la para um cálculo rápido ou para construir as suas
próprias funções e pequenos programas. Tudo está disponível em oito idiomas.

Este guia destina-se a principiantes absolutos. Começa com o cálculo mais
simples possível e avança até todo o poder da linguagem. Cada exemplo mostra
o que escreve e o que o epher responde.

Há seis formas de usar o epher. Escolha a que mais lhe convier:

| Versão | O que é | Ideal quando |
|---|---|---|
| **Linha de comandos** (CLI) | Comandos de texto num terminal | Vive no terminal e gosta de scripts |
| **REPL** | Uma sessão interativa do `epher` no prompt `epher>` | Quer ida e volta rápida sem sair do terminal |
| **Interface de terminal** (TUI) | Um programa de ecrã inteiro dentro do terminal | Quer uma aplicação de terminal com gráficos e histórico no ecrã |
| **Aplicação de ambiente de trabalho** | Um programa normal com a sua própria janela | Quer uma aplicação normal |
| **Aplicação web** (PWA) | Funciona no seu navegador, pode ser instalada, funciona offline | Quer o arranque mais rápido; sem instalação |
| **Editor** | A extensão do epher no seu editor de código ou aplicação de notas: a linguagem, ao vivo enquanto escreve | Quer escrever scripts como arquivos, ou guardar cálculos em notas markdown |

A aplicação de ambiente de trabalho, a linha de comandos, o REPL e a
interface de terminal são um só programa: um único download instala o
comando `epher`, que faz as quatro coisas. A aplicação web é a exceção:
não precisa de qualquer download. O editor é a outra exceção: a extensão do
epher traz a sua própria cópia da linguagem, por isso não precisa de
instalar a calculadora.

As seis versões compreendem exatamente a mesma linguagem. Aprenda-a uma
vez, use-a em qualquer lado.

## 1. A linguagem do epher

Este capítulo ensina a linguagem partilhada por todas as versões do epher.
Na aplicação web ou na aplicação de ambiente de trabalho, escreva uma
expressão e prima **Enter** (ou clique no botão **=**). Na CLI, inicie a
sessão com `epher repl` e escreva a seguir ao prompt `epher>`. Na TUI
(`epher tui`), basta escrever e premir **Enter**. Na CLI também pode
escrever `epher "expressão"` para avaliar uma expressão diretamente. Num
editor, escreva-o num arquivo `.epher` e a resposta aparece ao lado da linha
(capítulo 6).

### 1.1 O seu primeiro cálculo

Escreva isto:

```epher
2 + 3 * 4
```

O epher responde:

```text
14
```

A multiplicação é feita antes da adição, exatamente como na matemática.
Essa regra chama-se *precedência de operadores*.

### 1.2 Ordem das operações

A ordem de precedência completa, da mais forte para a mais fraca:

1. `!` fatorial e `%` porcentagem (ambos pós-fixos)
2. `^` potência
3. `*` e `/` multiplicação e divisão
4. `+` e `-` adição e subtração

Use parênteses para alterar a ordem:

```epher
(2 + 3) * 4
```

```text
20
```

O operador `^` calcula potências e funciona da direita para a esquerda:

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

(`2 ^ 3 ^ 2` significa `2 ^ (3 ^ 2)`, ou seja `2 ^ 9` = 512.)

As potências podem ser fracionárias. `2 ^ 0.5` é a raiz quadrada de 2:

```epher
2 ^ 0.5
```

```text
1.41421356237
```

A subtração e a divisão funcionam da esquerda para a direita:

```epher
10 - 3 - 2
```

```text
5
```

O sinal `%` é um operador pós-fixo que significa «dividido por 100»: `5%` é 0.05. Ele nunca olha os operadores à volta, por isso `200 + 10%` é 200.1. Para aumentar 200 em 10%, escreva a multiplicação:

```epher
200 * (1 + 10%)
```

```text
220
```


### 1.3 Os números especiais pi, e, tau e phi

As constantes famosas já vêm integradas:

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

Mais duas: `tau` é uma volta completa (2 pi) e `phi` é o número de ouro:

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

### 1.4 Comparações e lógica

Pode comparar números. O resultado é `true` ou `false`:

| Comparação | Significado |
|---|---|
| `a > b` | a é maior do que b |
| `a < b` | a é menor do que b |
| `a >= b` | a é maior ou igual a b |
| `a <= b` | a é menor ou igual a b |
| `a == b` | a é igual a b (repare no `=` duplo) |
| `a != b` | a não é igual a b |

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

Combine comparações com `and`, `or` e `not`:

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

### 1.5 Variáveis

Dê um nome a um valor com um único `=`:

```epher
x = 5
```

```text
5
```

O epher devolve-lhe o valor. A partir de agora, `x` pode ser usado em
qualquer lado:

```epher
x ^ 2
```

```text
25
```

Pode alterar uma variável sempre que quiser. Ela mantém o valor até o
alterar:

```epher
x = x + 1
```

```text
6
```

> Os nomes podem conter letras e sublinhados, como `radius` ou `my_total`.
> Não podem conter espaços nem começar com um número.

Três nomes são reservados: `i`, `j` e `k`, a unidade imaginária e as duas unidades quaterniônicas (secções 1.18 e 1.30).

A variável especial `ans` sempre guarda a resposta anterior, como a
tecla `Ans` de uma calculadora de bolso, útil para encadear cálculos:

```epher
2 + 3
ans * 2
```

```text
5
10
```

Uma lista pode encher vários nomes de uma vez, `{a, b} = list` desfaz
uma lista, da esquerda para a direita (a secção 1.11 mostra funções
que assim devolvem mais do que uma resposta):

```epher
{a, b} = {10, 20}; a + b
```

```text
{10, 20}
30
```

Uma posição que não quer usar escreve-se `_`:

```epher
{x, _} = {7, 8}; x
```

```text
{7, 8}
7
```

### 1.6 Constantes: nomes que nunca mudam

Uma *constante* é um nome para um valor que nunca muda, como o `pi`
integrado, mas escolhido por si. Defina uma com `const`:

```epher
const tax = 0.2
```
Definir uma constante não imprime nada; uma constante é um ajuste, como um `def`, não uma resposta; a ligação é real mesmo assim.

Use-a em qualquer sítio onde possa estar um número:

```epher
100 * (1 + tax)
```

```text
120
```

O valor é fixo: alterá-lo com `=` é um erro,

```epher
tax = 0.25
```

```text
error: cannot assign to constant tax
```

e redefini-la com um valor diferente também:

```epher
const tax = 0.25
```

```text
error: constant already defined: tax
```

As constantes diferem das variáveis noutro aspeto: tal como `pi`, funcionam
dentro das suas próprias funções.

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

Guarde uma constante para sessões futuras com `save tax`, exatamente como
uma função (capítulo 4.4).

> Uma variável e uma constante não podem partilhar o nome: depois de
> `const tax = 0.2`, `tax = ...` é sempre um erro. Escolha um nome novo ou
> inicie uma nova sessão.

### 1.7 Strings e print

Uma string é texto entre aspas duplas: `"hello"`. Strings se concatenam com `+`, comparam-se com `==` e `!=`, ordenam-se com `<` e `>` (ordem de dicionário), contam-se com `len` e indexam-se a partir de 1 como as listas:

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

Uma barra invertida dentro de uma string começa uma **sequência de
escape**: `\n` é uma linha nova, `\t` uma tabulação, e `\\` e `\"` são
a barra invertida e as aspas em si, assim uma string pode conter
aspas duplas:

```epher
s = "say \"hi\""
len("a\nb")
```

```text
say "hi"
3
```

**str(x)** escreve um valor como o painel de resposta faria, e
**print(a, b, …)** une os argumentos com espaços numa linha:

```epher
print("x =", 42)
```

```text
x = 42
```

Uma pequena biblioteca cobre o resto da escrita de relatórios.
**upper** e **lower** mudam a caixa, **trim** tira os espaços das
pontas, **substr** toma um pedaço (a partir de 1, como qualquer
índice), **find** informa onde um texto aparece (0 quando não está),
**replace** troca cada cópia de um texto por outra, **split** parte um
texto numa lista num separador, **join** cola uma lista num só texto,
e **fixed** escreve um número com exatamente as casas decimais que
pedir, o zero que um relatório quer, mantido:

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

### 1.8 Decisões com if

O `if` escolhe entre dois valores:

```epher
if 3 > 2 then 10 else 20
```

```text
10
```

A forma é sempre `if condição then valor_se_verdadeiro else
valor_se_falso`. A parte `else` é obrigatória.

Um exemplo mais útil, com uma variável:

```epher
price = 100
if price > 50 then 2 else 1
```

```text
100
2
```

> Um `if` também compara strings (seção 1.7): as duas ramas só precisam
> ser valores do mesmo tipo: números com números, strings com strings.

### 1.9 Ciclos com while

O `while` repete uma instrução enquanto uma condição se mantiver:

```epher
x = 0; while x < 5 do x = x + 1; x
```

```text
0
5
```

Leia esse script assim: *comece com x em 0; enquanto x for menor do que 5,
some 1 a x; depois mostre x.* O resultado é 5 porque o ciclo correu cinco
vezes.

> **Rede de segurança:** o epher para qualquer ciclo ao fim de 100 000
> passos e mostra `error: step limit exceeded`. Isto protege-o de ciclos que
> nunca terminariam. Se vir essa mensagem, a sua condição provavelmente
> nunca se tornou falsa.

Um ciclo também pode ser abandonado de propósito: a secção seguinte
acrescenta `break` e `continue`, e uma função acrescenta `return`
(secção 1.11).

### 1.10 Ciclos com for

`for` repete uma instrução uma vez por valor e reúne os valores do corpo numa lista: sobre um intervalo `start to end` (inclusive) com um `step` opcional, ou sobre os elementos de uma lista:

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

A variável do loop tem âmbito próprio do loop: depois, o nome volta a significar o que significava antes, enquanto atribuições a outros nomes no corpo persistem. Com print, um loop escreve linhas legíveis:

```epher
for k in 1 to 3 do print("line", k)
```

```text
{line 1, line 2, line 3}
```

A mesma rede de segurança de 100.000 passos limita um ciclo for como um while.

**Sair de um ciclo antes do fim.** `break` para o ciclo no sítio; os
valores recolhidos até aí são a resposta do ciclo. `continue` salta o
resto da passagem e passa ao valor seguinte. Ambos são instruções,
por isso ficam atrás de um `if`:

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

Leia a do meio assim: para k de 1 a 10, se k for 4, pare; caso
contrário, devolva k. A resposta do ciclo são os valores que viu antes
de parar. O último par mostra `continue` a contar: a lista recolhida
da linha for é o total acumulado - 1, depois 4, depois 9 - e as
passagens pares foram saltadas, por isso não acrescentaram nada. O
`total` final, 9, é a soma dos valores ímpares. Um `if` sem `else` não
acrescenta nada quando a sua condição é falsa: é assim que o primeiro
ciclo guarda só os ímpares, e é assim que um ciclo pode *filtrar* uma
lista além de a transformar.


### 1.11 As suas próprias funções com def

Uma função é um cálculo com um nome e parâmetros:

```epher
def f(x) = x ^ 2
```

Depois use-a:

```epher
f(7)
```

```text
49
```

As funções podem receber vários parâmetros:

```epher
def area(w, h) = w * h
area(3, 4)
```

```text
12
```

Também pode definir uma função sem parâmetros:

```epher
def answer() = 42
answer()
```

```text
42
```

**Um corpo com vários passos.** Quando uma expressão não chega, dê à
função um corpo `do … end`. As instruções correm uma após a outra pela
ordem, e o valor da última é a resposta:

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

O nome intermédio `c` vive dentro da chamada; não é visível de fora,
e duas chamadas não veem o `c` uma da outra.

**return: resposta já.** `return value` responde de imediato e salta
o resto do corpo, a forma natural para uma escolha com saída
antecipada:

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

`return` também deixa um ciclo que procura, no momento em que
encontra:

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

Uma regra mantém os blocos legíveis: o `end` fecha sempre o do da
função, um `if`, um `for` ou um `while` não leva `end`. Um corpo que
acaba sem resposta (digamos, que todos os caminhos não devolveram
nada) é um erro, não um silêncio: o epher diz-o e nomeia a função.

> **Mais do que uma resposta?** Devolva uma lista, e dê-lhe nome num
> só movimento com a desestruturação da secção 1.5:
> `{mean, sd} = {4, 1.6}`.

### 1.12 Recursão: uma função que se chama a si própria

O exemplo mais famoso são os números de Fibonacci:

```epher
def fib(n) = if n <= 1 then n else fib(n - 1) + fib(n - 2)
```

```epher
fib(10)
```

```text
55
```

`fib(10)` é o décimo número de Fibonacci. A função chama-se a si própria
com argumentos cada vez menores até chegar a `n <= 1`. Isto funciona porque
a forma `if ... then ... else ...` só calcula o ramo de que precisa.

> O corpo de uma função é uma expressão depois do `=`, ou um bloco
> `do … end` de várias instruções com `return` para saídas antecipadas
> (secção 1.11). Em vez disso, combine vários cálculos num script
> (secção seguinte) quando não é preciso uma função.

### 1.13 Scripts: várias instruções de uma vez

Um *script* é um conjunto de instruções unidas por `;` ou por quebras de
linha, que significam exatamente a mesma coisa, executadas uma após a outra:

```epher
x = 10; y = x + 5; x + y
```

```text
10
15
25
```

Os scripts são a forma de construir pequenos programas: defina variáveis,
faça ciclos e mostre um resultado final.

Um script também é **autocontido**: as constantes e funções que define
são suas, e são esquecidas quando o script termina; as suas variáveis
e `ans` permanecem. É isso que permite executar exemplo após exemplo:
um script que começa com `const tax = 0.25` executa-se da mesma forma
na décima vez como na primeira, seja o que for que os scripts anteriores
tenham definido. Se quiser que uma constante ou função de um script
permaneça na sessão, termine com `share`:

```epher
const tax = 0.2
total = 100 * (1 + tax)
share tax        # the session keeps tax; total stays with the script
```

As quebras de linha e o `;` são o mesmo separador, e pode misturá-los
livremente. O botão **Copiar** por cima de um exemplo de várias linhas
copia o script inteiro, e pode colá-lo diretamente no epher: o campo de
entrada na aplicação web e na aplicação de ambiente de trabalho, a
interface de terminal e o `epher repl` executam cada linha por ordem,
exatamente como se as tivesse escrito uma a uma. Unir várias instruções
com `;` numa só linha também funciona em todo o lado, incluindo a linha
de comandos de avaliação única (secção 4.1).

Um script também pode viver num arquivo com o tipo de arquivo `.epher`: a
extensão do editor executa-o ao vivo, com cada resposta ao lado da sua linha
(capítulo 6), e a linha de comandos executa-o pelo nome (secção 4.2).


Scripts podem carregar **comentários** - anotações para você que o epher ignora, no estilo PHP. `//` ou `#` comenta até o fim da linha, e `/* ... */` comenta um bloco. Uma nota sobre um comando fica no fim dele, depois de `//`, nunca dentro do comando:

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
### 1.14 Resultados exatos: frac, dec e big

Normalmente o epher calcula com números decimais, como uma
calculadora de bolso, e os resultados são arredondados a doze
algarismos significativos, como uma calculadora os mostra: `0.1 +
0.2` é `0.3`, nunca `0.30000000000000004`. As frações exatas estão
ativadas por predefinição, um resultado com uma boa fração de
denominador pequeno cujo decimal se repete mostra-se como tal.
`1 / 3` mostra-se como `1/3` sem pedir:

```epher
1 / 3
```

```text
1/3
```

Com **frações exatas desativadas** nas definições de resultados
(capítulo 2.2), a mesma divisão mostra `0.333333333333`. **frac(n,
d)** cria uma fração exata que se mantém exata ao longo dos cálculos:

```epher
frac(1, 3)
```

```text
1/3
```

As frações mantêm-se exatas ao longo dos cálculos:

```epher
frac(1, 3) * 3
```

```text
1
```

**dec(x)** cria um decimal exato. `0.1 + 0.2` mostra `0.3` em ambos
os casos, a diferença é aritmética:

```epher
0.1 * 3 - 0.3
dec(0.1) * 3 - dec(0.3)
```

```text
0.0000000000000000555111512313
0.0
```

O resultado de ponto flutuante carrega o pequeno erro de
arredondamento que todos os computadores cometem com números
decimais; o `dec()` mantém a aritmética exata.

**big(x)** cria um número inteiro exato, para valores demasiado grandes para
uma calculadora de bolso:

```epher
big(10 ^ 20)
```

```text
100000000000000000000
```

**Bases numéricas** escrevem inteiros como a comunidade matemática os
escreve: `0b` para binário, `0o` para octal, `0x` para hexadecimal (o
prefixo muda a grafia, nunca o valor):

```epher
0b1010 + 0xFF
```

```text
265
```

Converta de volta com **bin(x)**, **oct(x)** e **hex(x)**. Dão a grafia
com prefixo de um número inteiro, pronta para ser usada de novo:

```epher
hex(255)
bin(10)
```

```text
0xff
0b1010
```

**exact(x)** reconstrói a fração exata por trás de um resultado decimal: qualquer valor com uma boa fração de denominador pequeno é mostrado assim. É a mesma reconstrução que os aplicativos usam por padrão, por isso `1 / 3` normalmente aparece como `1/3`:

```epher
exact(0.3333333333333333)
exact(0.30000000000000004)
```

```text
1/3
3/10
```

Um valor irracional como `pi` não tem boa fração, então `exact()` o deixa como está.

Os verbos de formatação escrevem um número em outra notação. **scientific(x)** usa um dígito antes do expoente, **engineering(x)** expoentes em passos de três (a mantissa fica entre 1 e 1000), e **grouped(x)** insere espaços finos como separadores de milhares:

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

O aplicativo web e o TUI também oferecem essas opções de exibição (capítulos 2.2 e 5.2): frações exatas ligadas ou desligadas, notação Auto/científica/engenharia e separadores de milhares. Os ajustes só mudam a exibição; os valores continuam números decimais comuns.

### 1.15 Funções integradas

O epher tem as funções de uma calculadora científica, agrupadas por família.

A trigonometria funciona em radianos. Use `deg` e `rad` para converter:

| Função | Significado | Exemplo | Resultado |
|---|---|---|---|
| `sin(x)`, `cos(x)`, `tan(x)` | funções trigonométricas | `sin(pi / 2)` | `1` |
| `asin(x)`, `acos(x)`, `atan(x)` | trigonométricas inversas | `atan(1)` | `0.7853981633974483` |
| `atan2(y, x)` | ângulo do ponto (x, y) | `atan2(1, 1)` | `0.7853981633974483` |
| `deg(x)` | radianos → graus | `deg(pi)` | `180` |
| `rad(x)` | graus → radianos | `rad(180)` | `3.14159265359` |
| `sinh(x)`, `cosh(x)`, `tanh(x)` | funções hiperbólicas | `sinh(1)` | `1.1752011936438014` |
| `asinh(x)`, `acosh(x)`, `atanh(x)` | hiperbólicas inversas | `acosh(1)` | `0` |

Potências, raízes e logaritmos (numa calculadora, `log` é de base 10):

| Função | Significado | Exemplo | Resultado |
|---|---|---|---|
| `sqrt(x)` | raiz quadrada | `sqrt(16)` | `4` |
| `cbrt(x)` | raiz cúbica | `cbrt(-27)` | `-3` |
| `root(n, x)` | raiz de ordem n | `root(3, 8)` | `2` |
| `exp(x)` | e elevado a x | `exp(1)` | `2.71828182846` |
| `ln(x)` | logaritmo natural | `ln(e)` | `1` |
| `log(x)` | logaritmo de base 10 | `log(100)` | `2` |
| `log2(x)` | logaritmo de base 2 | `log2(8)` | `3` |
| `logb(b, x)` | logaritmo na base b | `logb(2, 8)` | `3` |
| `hypot(a, b)` | hipotenusa | `hypot(3, 4)` | `5` |
| `5!` (também `fact(n)`) | fatorial | `5!` | `120` |

Arredondamento, sinais e números inteiros:

| Função | Significado | Exemplo | Resultado |
|---|---|---|---|
| `abs(x)` | valor absoluto | `abs(-3)` | `3` |
| `floor(x)` / `ceil(x)` | arredondar para baixo / para cima | `floor(2.7)` | `2` |
| `round(x)` | mais próximo, metades para longe de zero | `round(2.5)` | `3` |
| `trunc(x)` | eliminar a parte fracionária | `trunc(-2.9)` | `-2` |
| `sign(x)` | -1, 0 ou 1 | `sign(-5)` | `-1` |
| `ncr(n, r)` | combinações | `ncr(52, 5)` | `2598960` |
| `npr(n, r)` | permutações | `npr(5, 2)` | `20` |
| `gcd(a, b)` / `lcm(a, b)` | divisores e múltiplos comuns | `gcd(12, 18)` | `6` |
| `mod(a, b)` | resto | `mod(7, 3)` | `1` |

Primos e divisores trabalham com números inteiros:

| Função | Significado | Exemplo | Resultado |
|---|---|---|---|
| `isprime(n)` | verdadeiro quando n é primo | `isprime(97)` | `true` |
| `nextprime(n)` / `prevprime(n)` | os primos mais próximos | `nextprime(10)` | `11` |
| `factors(n)` | fatoração em primos | `factors(360)` | `2^3 * 3^2 * 5` |
| `totient(n)` | totiente de Euler | `totient(12)` | `4` |
| `ndivisors(n)` | quantos divisores n tem | `ndivisors(360)` | `24` |
| `modpow(b, e, m)` | b elevado a e, módulo m, exato | `modpow(2, 10, 1000)` | `24` |


As estatísticas aceitam qualquer número de argumentos:

| Função | Significado | Exemplo | Resultado |
|---|---|---|---|
| `sum(...)` / `product(...)` | totais | `sum(1, 2, 3)` | `6` |
| `mean(...)` | média | `mean(1, 2, 3)` | `2` |
| `median(...)` | valor central | `median(1, 2, 3, 4)` | `2.5` |
| `min(...)` / `max(...)` | menor / maior | `max(4, 1, 3)` | `4` |
| `variance(...)` / `stdev(...)` | dispersão dos valores | `stdev(2, 4)` | `1` |

As camadas exatas da secção 1.12 mantêm-se:

| Função | Significado | Exemplo | Resultado |
|---|---|---|---|
| `frac(n, d)` | fração exata | `frac(1, 3)` | `1/3` |
| `dec(x)` | decimal exato | `dec(0.1)` | `0.1` |
| `big(x)` | número inteiro exato | `big(10 ^ 20)` | `100000000000000000000` |
| Binário, octal, hex | `0b…`, `0o…`, `0x…` | `0xFF + 0b1` |
| Grafia em base | `bin(x)`, `oct(x)`, `hex(x)` | `hex(255)` |
| Primos | `isprime(n)`, `factors(n)`, … | `factors(360)` |
| `bin(x)` / `oct(x)` / `hex(x)` | grafia com prefixo na base 2 / 8 / 16 | `hex(255)` | `0xff` |

Combinam-se como tudo o resto:

```epher
min(sqrt(16), 5)
```

```text
4
```

As constantes físicas usam unidades SI, como as astronómicas da secção 1.16:

| Nome | Significado | Valor |
|---|---|---|
| `G` | constante gravitacional de Newton | 6.6743e-11 |
| `gamma` | constante de Euler-Mascheroni | 0.577215664902 |
| `q_e` | carga elementar | 1.602176634e-19 |
| `ev` | elétron-volt, em joules | 1.602176634e-19 |
| `eps_0` | permissividade do vácuo | 8.8541878128e-12 |
| `mu_0` | permeabilidade do vácuo | 1.25663706212e-6 |
| `z_0` | impedância do vácuo | 376.730313668 |
| `m_e` | massa do elétron | 9.1093837139e-31 |
| `m_p` | massa do protão | 1.67262192595e-27 |
| `m_n` | massa do neutrão | 1.67492750056e-27 |
| `m_u` | unidade de massa atómica | 1.66053906892e-27 |
| `a_0` | raio de Bohr | 5.29177210544e-11 |
| `alpha` | constante de estrutura fina | 0.0072973525643 |
| `r_inf` | constante de Rydberg | 10973731.568160 |
| `mu_b` | magnéton de Bohr | 9.2740100783e-24 |
| `n_a` | constante de Avogadro | 6.02214076e23 |
| `faraday` | constante de Faraday, C/mol | 96485.33212 |
| `r_gas` | constante molar dos gases | 8.31446261815 |
| `atm` | atmosfera padrão, em pascais | 101325 |
| `wien` | constante de comprimento de onda de Wien | 0.002897771955 |
| `phi_0` | quanto de fluxo magnético | 2.067833848e-15 |
| `m_P` | Planck-Masse | 2.176434e-8 |
| `l_P` | Planck-Länge | 1.616255e-35 |
| `t_P` | Planck-Zeit | 5.391247e-44 |
| `r_e` | klassischer Elektronenradius | 2.8179403205e-15 |
| `lambda_c` | Compton-Wellenlänge | 2.42631023867e-12 |
| `mu_n` | Kernmagneton | 5.050783699e-27 |


### 1.16 Ler erros

Quando algo corre mal, o epher diz-lhe em vez de adivinhar:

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

O último exemplo é importante: o epher diz-lhe exatamente que nome não
conhece, para poder corrigir a sua expressão.

### 1.17 Referência rápida

| O quê | Sintaxe | Exemplo |
|---|---|---|
| Somar, subtrair, multiplicar, dividir | `+ - * /` | `7 / 2` |
| Potência | `^` (da direita para a esquerda) | `2 ^ 10` |
| Fatorial | `!` (pós-fixo) | `5!` |
| Porcentagem | `%` (pós-fixo) | `200 * (1 + 10%)` |
| Parênteses | `( )` | `(2 + 3) * 4` |
| Constantes | `pi`, `e`, `tau`, `phi` | `2 * pi` |
| Notação científica | `2.5e-3` | `6.02e23` |
| Comparar | `> < >= <= == !=` | `3 >= 2` |
| Lógica | `and or not` | `a > 1 and a < 10` |
| Variável | `name = value` | `x = 5` |
| Constante | `const name = value` | `const tax = 0.2` |
| Decisão | `if c then a else b` | `if x > 0 then 1 else -1` |
| Escolher instruções | `if c then instrução [else instrução]` | `if k == 4 then break` |
| Ciclo | `while c do statement` | `while x < 5 do x = x + 1` |
| Ciclo for | `for k in a to b step s do instrução` | `for k in 1 to 5 do k^2` |
| Sair / saltar um ciclo | `break`, `continue` | `if k == 4 then break` |
| Função | `def name(params) = expr` ou `do … end` | `def f(x) = x ^ 2` |
| Resposta já | `return value` | `if ok then return x` |
| Vários nomes | `{a, b} = list` (`_` salta) | `{m, sd} = stats(d)` |
| Strings | `"..."`, `+` une, `s[k]`, `==`, `<` | `"a" + "b"` |
| Biblioteca de strings | `upper` `lower` `trim` `substr` `split` `join` `find` `replace` `fixed` | `split("a,b", ",")` |
| Print | `print(a, b, ...)` | `print("x =", 42)` |
| Script | instruções unidas por `;` ou quebras de linha | `x = 1; x + 1` |
| Fração exata | `frac(n, d)` | `frac(1, 3)` |
| Decimal exato | `dec(x)` | `dec(0.1) + dec(0.2)` |
| Número inteiro exato | `big(x)` | `big(10 ^ 20)` |
| Reconstruir uma fração | `exact(x)` | `exact(0.3333333333333333)` |
| Científica, engenharia, agrupada | `scientific(x)` `engineering(x)` `grouped(x)` | `engineering(12345)` |
| Unidade imaginária | `i`, ou um literal `4i` | `sqrt(-1)` |
| Partes de um complexo | `re(z)` `im(z)` `arg(z)` `conj(z)` `abs(z)` | `re(3 + 4i)` |
| Resolver uma equação | `solve lhs == rhs` | `solve x^2 == 9` |
| Derivada numérica | `derivative(expr, x)` | `derivative(x^2, 3)` |
| Integral definida | `integral(expr, a, b)` | `integral(x^2, 0, 3)` |
| Binário, octal, hex | `0b…`, `0o…`, `0x…` | `0xFF + 0b1` |
| Grafia em base | `bin(x)`, `oct(x)`, `hex(x)` | `hex(255)` |
| Primos | `isprime(n)`, `factors(n)`, … | `factors(360)` |
| Literal de lista | `{…}` | `{1, 2, 3}` |
| Elemento de lista | `list[k]` (base 1) | `{5, 6}[2]` |
| Estatística de lista | `mean(lista)`, `median(lista)`, … | `stdev(d)` |
| Forma de lista | `len(s)`, `sort(s)`, `mode(s)`, `range(s)`, `quartile(s, k)` | `quartile(d, 1)` |
| Regressão linear | `linreg(xs, ys)` | `linreg(x, y)` |
| Família de regressão | `quadreg` `expreg` `powreg` `logreg` | `quadreg(xs, ys)` |
| Família normal | `normpdf` `normcdf` `invnorm` | `invnorm(0.975)` |
| Família t | `tpdf` `tcdf` `invt` | `invt(0.975, 10)` |
| Família qui-quadrado | `chi2pdf` `chi2cdf` `invchi2` | `chi2cdf(3.84, 1)` |
| Famílias discretas | `binompdf` `binomcdf` `poissonpdf` `poissoncdf` | `binomcdf(2, 10, 0.5)` |
| Testes e intervalos | `ztest` `ttest` `zinterval` `tinterval` `chisq_gof` | `tinterval(d, 0.95)` |
| ANOVA e t emparelhado | `anova(listas...)`, `ttestpaired(a, b)` | `anova(g1, g2, g3)` |
| Gráficos de dados | `graph scatter(xs, ys)` `histogram(data)` `boxplot(data)` | `graph boxplot(d)` |
| Números aleatórios | `random()`, `random(a, b)`, `randint(a, b)`, `randseed(n)` | `randint(1, 6)` |
| Sorteios normais | `randn(mu, sigma)` | `randn(0, 1)` |
| Explorador de constantes | Ajuda → Constantes: todas as constantes, agrupadas | Ajuda → Constantes |
| Grandeza | `5 m`, `60 mile/hr`, `1 km` | `2 m^2` |
| Converter | `expr in unidade` ou `expr -> unidade` | `72 km/hr in m/s` |
| Prefixos | `k M G T m µ n p` escalam qualquer unidade | `5 km`, `3 MPa`, `1 GHz` |
| E, OU bit a bit | `a & b`, `a \| b` | `0xFF & 0x0F` |
| OU exclusivo bit a bit | `a xor b` | `5 xor 3` |
| NÃO bit a bit | `~a` | `~0` |
| Deslocamentos | `a << n`, `a >> n` | `1 << 8` |
| Tamanho de palavra | `bits(n)` para 8, 16, 32, 64 | `bits(8)` |
| Relação implícita | `graph lhs == rhs` | `graph x^2 + y^2 == 1` |
| Literal de matriz | `[[1, 2], [3, 4]]` | `[[1, 2], [3, 4]] * [[5, 6], [7, 8]]` |
| Funções matriciais | `det` `inv` `transpose` `trace` `dim` `ref` `rref` | `rref([[2, 1, 5], [1, -1, 1]])` |
| Resolutor TVM | `tvm_n` `tvm_i` `tvm_pv` `tvm_pmt` `tvm_fv` | `tvm_pmt(360, 0.08/12, -100000, 0)` |
| VAL e TIR | `npv(rate, flows)` `irr(flows)` | `irr({-100, 60, 60})` |
| Amortização | `amort(p, r, n, k)` | `amort(1000, 0.01, 12, 6)` |
| Juros | `simple_interest` `compound_interest` | `compound_interest(1000, 0.05, 2)` |

### 1.18 Números complexos

epher calcula com números complexos automaticamente. A unidade imaginária é **i**, exatamente como `pi`:

```epher
i ^ 2
sqrt(-1)
```

```text
-1
i
```

Ao contrário de qualquer outro nome interno, `i` não pode ser reutilizado: `i = 5` é recusado, por isso a unidade imaginária nunca pode ser encoberta - nem por uma atribuição, nem por uma sessão antiga guardada. `j` e `k`, as outras duas unidades quaterniônicas (secção 1.30), seguem a mesma regra.

Escreva um número complexo com o sufixo `i`, sem sinal de multiplicação: `3 + 4i` é um literal, `2.5i` funciona, e os literais com base também (`0xFFi`). A aritmética usual se estende: somar, subtrair, multiplicar, dividir e potências funcionam, e `i` segue a precedência normal (`i ^ 2` se liga como qualquer potência).

As funções reais também se estendem. Com um argumento complexo elas calculam no plano complexo; com um argumento real fora do domínio real devolvem o resultado complexo principal em vez de um erro:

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

(`exp(i * pi)` é exatamente `-1`; os últimos dígitos são o ruído de `sin(pi)` na aritmética do computador.)

Quatro funções leem as partes de um número complexo, e `abs()` é o seu módulo:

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

As funções só de inteiros (`fact`, `gcd`, `floor`, `isprime`, ...) rejeitam argumentos complexos com um erro de tipo.

### 1.19 Resolver equações

**solve** encontra as raízes de uma equação em uma variável. A equação usa `==`:

```epher
solve x^2 == 5*x + 6
```

```text
x = -1, x = 6
```

Equações polinomiais (construídas com `+ - * ^` e constantes) dão todas as raízes, reais e complexas:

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

A variável a resolver é `x` quando aparece, senão a única outra variável. Constantes e variáveis ligadas agem como parâmetros:

```epher
const kk = 3
solve kk*x == 12
```

```text
x = 4
```

Qualquer outra equação é varrida numericamente em -100..100: as raízes são enquadradas por mudanças de sinal, então `solve sin(x) == 0.5` lista cada raiz do intervalo. Dois limites honestos: uma raiz onde a função apenas toca o zero (como `x^2 == 0` pelo caminho numérico) pode ser perdida, e equações com várias variáveis não ligadas são um erro.

### 1.20 Cálculo: derivada e integral

**derivative(expr, p)** é a derivada numérica de `expr` em `p`. O primeiro argumento continua uma expressão, e a sua variável livre é a que se deriva:

```epher
derivative(x^2, 3)
derivative(sin(t), 0)
```

```text
6
1
```

Como o argumento continua uma expressão, a derivada pode ser grafada: `graph derivative(x^3 - x, x)` desenha a curva das inclinações.

**integral(expr, a, b)** é a integral definida de `a` a `b`, calculada por quadratura adaptativa de Simpson:

```epher
integral(x^2, 0, 3)
integral(sin(x), 0, pi)
```

```text
9
2
```

`integral(x^2, 3, 0)` é `-9` (a integral com sinal), e um limite superior gravável funciona: `graph integral(x^2, 0, x)`.

Ambos são numéricos; as expressões precisam ter valores reais no intervalo, e uma expressão com várias variáveis é um erro.

### 1.21 Dados: listas, estatística e regressão

Uma lista é uma coluna de números entre chavetas: `{1, 2, 3}`. Os
elementos são expressões, a lista vazia `{}` é permitida, e uma lista
liga-se a um nome como qualquer valor:

```epher
d = {12, 15, 14, 16, 13, 15, 14, 17}
d[2]
len(d)
```

`list[k]` é o k-ésimo elemento, com base 1 como numa calculadora; um
índice fora da lista é um erro. O parêntese reto liga mais forte que
`^`, por isso `d[2]^2` é `(d[2])^2`.

A aritmética sobre uma lista é elemento a elemento, com um número
simples aplicado a cada elemento:

```epher
{1, 2, 3} * 2
{1, 2, 3} + 10
```

Duas listas têm de ter o mesmo comprimento para `+ - * / ^`. `==` e
`!=` comparam listas inteiras; as comparações de ordem rejeitam-nas.

As funções estatísticas aceitam uma lista como único argumento (a
forma com vários argumentos mantém-se, `mean(1, 2, 3)` continua a
funcionar): `sum product mean median mode variance stdev min max
range`. As novas funções de forma são `len(lista)`, `sort(lista)`
(cópia crescente), `mode(lista)` (valor mais frequente, o menor em
caso de empate), `range(lista)` (maior menos menor valor) e
`quartile(lista, k)` para k em 1..3 (quartis à moda TI, mediana das
metades):

```epher
mean(d)
median(d)
quartile(d, 1)
```

**linreg(xs, ys)** ajusta a reta dos mínimos quadrados a duas listas
do mesmo comprimento e informa-a com o coeficiente de correlação r:

```epher
linreg({1, 2, 3, 4}, {2.1, 4.2, 5.8, 8.1})
```

A reta ajustada é uma apresentação, como as raízes de solve; a imagem
do ajuste vive no gráfico de dispersão (secção 1.22).

O resto da família de regressão ajusta os modelos para os quais as calculadoras crescem: **quadreg** ajusta `y = a*x^2 + b*x + c` (pelo menos 3 pontos), **expreg** ajusta `y = a*e^(b*x)` (y > 0), **powreg** ajusta `y = a*x^b` (x e y > 0), e **logreg** ajusta `y = a + b*ln(x)` (x > 0). Cada um informa o modelo com o seu r:

```epher
quadreg({1, 2, 3, 4}, {1, 4.1, 8.9, 16.2})
expreg({1, 2, 3}, {2.7, 7.4, 20.1})
```

```text
y = 1.05*x^2 + -0.21*x + 0.2 (r = 0.9999)
y = 0.9911*e^(1.0037*x) (r = 1)
```

O r de um ajuste transformado é a correlação do par linearizado: o mesmo número que TI e NumWorks informam. Cada modelo também se desenha sobre um gráfico de dispersão: `graph scatter(xs, ys, quadreg)` (ou expreg, powreg, logreg) traça os pontos com a curva desse modelo.

### 1.22 Distribuições e testes de hipótese

As funções de probabilidade cobrem a normal padrão, a t de Student,
o qui-quadrado, a binomial e a de Poisson. A família normal aceita um
ou três argumentos, um só argumento é a normal padrão:

```epher
normcdf(1.96)
invnorm(0.975)
normcdf(12, 10, 2)
```

`normpdf(x[, mu, sigma])`, `normcdf(x[, mu, sigma])`, `invnorm(p[,
mu, sigma])`; `tpdf(x, df)`, `tcdf(x, df)`, `invt(p, df)`;
`chi2pdf(x, df)`, `chi2cdf(x, df)`, `invchi2(p, df)`;
`binompdf(k, n, p)`, `binomcdf(k, n, p)`; `poissonpdf(k, lambda)`,
`poissoncdf(k, lambda)`. As funções `inv*` respondem à pergunta
inversa: `invt(0.975, 10)` é o valor de t abaixo do qual está 97.5 %
da massa.

Os testes tomam uma lista de dados e informam o estatístico e o valor
p bilateral como texto de apresentação; os intervalos informam
`(baixo, alto)` no nível que nomear:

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

`ttest(dados, mu0)` e `tinterval(dados, nível)` usam o desvio padrão
amostral (n−1); `ztest(dados, mu0, sigma)` e `zinterval(dados, sigma,
nível)` precisam do sigma conhecido. `chisq_gof(observados,
esperados)` é o teste de ajuste com k−1 graus de liberdade. Os
resultados são textos de apresentação: legíveis e copiáveis, mas a
aritmética não pode tocá-los.

Mais dois testes compartilham a mesma forma. **anova(lista1, lista2, …)** é a análise de variância de um fator sobre dois ou mais grupos (comprimentos desiguais são permitidos) e informa F com o seu valor p:

```epher
anova({1, 2, 3}, {4, 5, 6}, {7, 8, 9})
```

```text
F = 27, p = 0.001
```

**ttestpaired(a, b)** é o teste t emparelhado: toma as diferenças de duas listas de mesmo comprimento e testa-as contra 0, o teste de sala de aula "antes e depois":

```epher
ttestpaired({80, 85, 90}, {82, 84, 91})
```

```text
t = -0.7559, p = 0.5286
```

### 1.23 Gráficos de dados

A família de gráficos também aceita listas: um gráfico de dispersão,
um histograma e um gráfico de caixa. Um gráfico de dados ocupa o
painel sozinho, como um sistema solar, o comando mais recente ganha,
e `graph clear` esvazia-o.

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

**scatter(xs, ys)** desenha os pontos e, com dois ou mais, a reta dos
mínimos quadrados, com a legenda `y = a*x + b (r = …)`.
**histogram(dados[, classes])** desenha um histograma de frequências;
o número de classes é opcional (regra de Sturges por predefinição) e
tem de ser um inteiro entre 1 e 50. **boxplot(dados)** desenha o
gráfico de caixa: mínimo, Q1, mediana, Q3, máximo, com bigodes até
aos extremos. A janela abre ajustada aos dados, as palavras-chave
`from a to b` continuam a não se aplicar, e, depois de desenhado, o
gráfico amplia exatamente como um gráfico de curvas: a roda do rato, um
pinça e o controlo de zoom funcionam, e a exportação guarda o que o
painel mostra.

Uma terceira palavra opcional escolhe o modelo: `graph scatter(xs, ys, quadreg)` (ou expreg, powreg, logreg) desenha esse ajuste em vez da reta.
### 1.24 Números aleatórios

`random()` sorteia um número uniforme em `[0, 1)`, `random(a, b)` um em
`[a, b)`, e `randint(a, b)` um inteiro do intervalo fechado `[a, b]`,
um lançamento de dados:

```epher
randseed(7)
randint(1, 6)
```

```text
7
3
```

A sequência é reproduzível: `randseed(n)` reinicia o gerador com `n` e
mostra-o, por isso a mesma semente repete os mesmos sorteios em cada
sessão e em cada interface.

**randn(mu, sigma)** sorteia da distribuição normal com média mu e desvio padrão sigma (a Desmos chama de randomNormal, a TI de randNorm):

```epher
randseed(7)
randn(0, 1)
```

```text
7
1.36499229746
```

A mesma semente repete os mesmos sorteios, exatamente como os uniformes.

### 1.25 Unidades e conversão

Um número seguido de uma unidade torna-se uma *grandeza*: o valor em
unidades SI mais as suas dimensões. A tabela de unidades cobre as
unidades SI de base e derivadas (`m`, `s`, `kg`, `A`, `K`, `mol`, `cd`,
`Hz`, `N`, `Pa`, `J`, `W`, `C`, `V`, `F`, `ohm`, `S`, `Wb`, `T`, `H`,
`lm`, `lx`, `Bq`, `Gy`, `Sv`), as unidades do dia a dia (`min`, `hr`,
`d`, `yr`, `L`, `t`, `bar`, `atm`, `torr`, `psi`, `eV`, `mile`, `yd`,
`ft`, `inch`, `nmi`, `lb`, `oz`, `gal`, `qt`, `pt`, `mph`, `knot`) e
os sufixos de astronomia da secção 1.16. Unidades compostas encadeiam:
`60 mile/hr` e `5 m/s^2` são unidades únicas.

```epher
60 mile/hr
```

```text
60 mile/hr
```

Os prefixos SI escalam qualquer uma delas: `k M G T m µ n p` são quilo,
mega, giga, tera, mili, micro, nano, pico, `5 km`, `3 MPa`, `1 GHz`
funcionam, e `2 kg` é o próprio quilograma.

As dimensões são verificadas: somar ou comparar grandezas com unidades
diferentes dá erro em vez de misturar metros e segundos:

```epher
5 m + 3 s
```

```text
error: dimension error: cannot add 5 m and 3 s
```

A aritmética compõe as dimensões: `5 m * 3 m` é `15 m^2`, `(3 m)^2` é
`9 m^2`, `sqrt(4 m^2)` é `2 m`, e uma expressão inteira cujas dimensões
se cancelam volta a ser um número vulgar (`5 m / 5 m` é `1`). Os
resultados preferem o nome derivado exato quando as dimensões
coincidem com um, `5 kg * 3 m / 1 s^2` responde `15 N`.

**Conversão.** `expr in unidade` (ou `expr -> unidade`) mostra uma
grandeza na unidade nomeada; as dimensões têm de coincidir. `in` liga
com a menor precedência dos operadores, por isso `5 m + 3 m in km`
converte a soma inteira:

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

As escalas de temperatura (Celsius, Fahrenheit) não são unidades aqui,
os kelvins são, e `K` funciona como qualquer outra.


### 1.26 Operações bit a bit

Os literais de base da secção 1.13 são feitos para isto: `0b101`,
`0o17`, `0xFF`. Os operadores bit a bit trabalham com números inteiros
e respondem com inteiros exatos:

```epher
0xFF & 0x0F
```

```text
15
```

| Operador | Significado |
|---|---|
| `a & b` | e bit a bit |
| `a \| b` | ou bit a bit |
| `a xor b` | ou exclusivo bit a bit |
| `~a` | não bit a bit (complemento para dois) |
| `a << n` | deslocar à esquerda (multiplicar por 2^n) |
| `a >> n` | deslocar à direita, aritmético (dividir por 2^n, arredondando para baixo) |

Os resultados são inteiros `big` exatos, por isso `1 << 60` conserva
cada dígito. O tamanho de palavra é de 64 bits por predefinição: os
resultados são lidos como complemento para dois com sinal, por isso
`~0` é -1 e `1 << 100` envolve em 0. `bits(n)` muda o tamanho de
palavra para 8, 16, 32 ou 64, e `bits()` informa-o:

```epher
bits(8)
~0
```

```text
8
-1
```

Um deslocamento negativo inverte a direção (`8 << -1` é `4`). O `and`
e o `or` booleanos mantêm os seus significados; `&` e `|` são as
grafias bit a bit.


### 1.27 Relações implícitas

Uma equação com duas incógnitas traça-se como uma curva: a família de gráficos amostra a relação com marching squares e desenha o seu contorno zero. O círculo, a parábola e a reta vertical, cada um com um único comando:

```epher
graph x^2 + y^2 == 1
```

```epher
graph y == x^2
```

```epher
graph x == 2
```

A relação é amostrada sobre o quadrado de `from a to b` (ou a janela predefinida), por isso `graph x^2 + y^2 == 1 from -2 to 2` enquadra a janela do círculo. Tudo o que uma curva faz aplica-se: a legenda rotula a equação, os controlos deslizantes animam as suas constantes, e a imagem amplia, desloca e exporta como qualquer outra. Os preenchimentos de desigualdade (`y < …`, `y > …`) continuam a ser curvas sombreadas; uma relação não tem pontos de interesse.


### 1.28 Matrizes

Uma matriz é uma grelha de números, escrita como linhas de listas:
`[[1, 2], [3, 4]]` é a matriz 2×2. `+` e `-` são elemento a elemento
(formas iguais), `*` é o produto de matrizes, um número escala
elemento a elemento, e `^` é a potência inteira de matrizes (`A ^ 0` é
a identidade, por isso as potências precisam de matrizes quadradas).
`M[2][1]` é o elemento da linha 2, coluna 1, as linhas indexam como
listas, a partir de 1.

```epher
[[1, 2], [3, 4]] * [[5, 6], [7, 8]]
```

```text
[[19, 22], [43, 50]]
```

As funções matriciais cobrem o mínimo da sala de aula: `det(M)` (só
quadradas), `inv(M)` (as singulares dão erro), `transpose(M)`,
`trace(M)` (quadradas), `dim(M)` (a lista `{linhas, colunas}`), e
`ref(M)` com `rref(M)` para a redução. Os sistemas lineares resolvem-se
com rref na matriz aumentada:

```epher
rref([[2, 1, 5], [1, -1, 1]])
```

```text
[[1, 0, 2], [0, 1, 1]]
```

As linhas leem `x = 2`, `y = 1`, a última coluna da matriz aumentada
reduzida. As frações exatas aparecem dentro das matrizes como nas
listas, por isso `inv([[1, 2], [3, 4]])` mostra `[[-2, 1], [3/2,
-1/2]]`.


### 1.29 Astronomia e o sistema solar

O epher fala astronomia: sufixos de unidade, constantes físicas, funções
de calendário e tempo, e uma efeméride em direto para o Sol, a Lua, os
planetas e Plutão. Tudo funciona offline.

**Unidades que falam astronomia.** Escreva um número seguido de um sufixo
de unidade e o epher converte para unidades SI de imediato:

| Sufixo | Unidade | Converte para |
|---|---|---|
| `AU` ou `au` | unidade astronómica | metros |
| `pc` | parsec | metros |
| `ly` | ano-luz | metros |
| `deg` | grau | radianos |
| `arcmin`, `arcsec` | minuto e segundo de arco | radianos |
| `min`, `hr`, `d`, `yr` | minuto, hora, dia, ano juliano | segundos |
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

Um exemplo resolvido por sufixo, pronto a copiar:

| Sufixo | Experimente | Resultado |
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

Os sufixos fazem parte da gramática: nenhuma constante própria pode mudar
o que `3.2 AU` significa, e o `h` continua a ser a constante de Planck; as
horas escrevem-se `hr`. As funções devolvem contagens em unidades
naturais; um sufixo converte uma contagem para SI, por isso `mag2jy(20)`
é uma contagem em janskys e `mag2jy(20) Jy` é o mesmo fluxo em watts por
metro quadrado hertz.

**Constantes astronómicas.** `au`, `pc`, `ly`, `c`, `g`, `h`, `h_bar`,
`k_b`, `sigma_sb`, `m_sun`, `r_sun`, `l_sun`, `m_earth`, `r_earth`, `m_moon`, `r_moon`
funcionam como `pi`, e pode sombreá-las com as suas próprias constantes.

Um exemplo por constante, pronto a copiar:

| Constante | Grandeza | Experimente | Resultado |
|---|---|---|---|
| `au` | unidade astronómica | `1 au in km` | `149597870.7 km` |
| `pc` | parsec | `pc / au` | `206264.806247` |
| `ly` | ano-luz | `ly / au` | `63241.0770843` |
| `c` | velocidade da luz (m/s) | `c / 1000` | `299792.458` (km/s) |
| `g` | gravidade padrão (m/s²) | `g` | `9.80665` |
| `h` | constante de Planck (J·s) | `h` | `0.000000000000000000000000000000000662607015` |
| `h_bar` | constante de Planck reduzida | `h_bar` | `0.000000000000000000000000000000000105457181765` |
| `k_b` | constante de Boltzmann (J/K) | `k_b` | `0.00000000000001380649` |
| `sigma_sb` | constante de Stefan-Boltzmann | `sigma_sb * 5772 ^ 4` | `12902411456/205` (o fluxo à superfície do Sol, cerca de 62,9 MW/m²) |
| `m_sun` | massa solar (kg) | `m_sun / m_earth` | `332954.355179` |
| `r_sun` | raio solar (m) | `r_sun / r_earth` | `109.197928112` |
| `l_sun` | luminosidade solar (W) | `l_sun / (4 * pi * (1 au) ^ 2)` | `1361.16646541` (a constante solar) |
| `m_earth` | massa da Terra (kg) | `m_earth / m_moon` | `81.342958322` |
| `r_earth` | raio da Terra (m) | `r_earth / r_moon` | `3.66697363877` |
| `m_moon` | massa lunar (kg) | `m_moon / m_earth` | `0.0122936271391` |
| `r_moon` | raio lunar (m) | `r_earth / r_moon` | `3.66697363877` |


**Datas e tempo.** `jd(y, m, d [, hr])` e `mjd(...)` convertem uma data do
calendário numa data juliana; `now()` lê o instante atual:

```epher
jd(2000, 1, 1, 12)
```

```text
2451545
```

`delta_t(jd)` é a correção TT - UT1, e `lst(jd, lon)` é o tempo sidéreo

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

**Ler de volta um dia juliano.** Um dia juliano é apenas uma contagem de dias: precisa de ser traduzido antes de se ler como uma data. A conversão padrão da comunidade (Meeus, «Astronomical Algorithms», cap. 7; a rotina `jd2cal` do IAU SOFA) transforma um JD na **data do calendário gregoriano** e na **hora do relógio em TU**; a notação é a data-hora **ISO 8601** que o JPL Horizons e o astropy imprimem. A epher tem as três formas como funções incorporadas: `date(jd)` dá o `{year, month, day}`, `time(jd)` dá a hora como `{hour, minute, second}` em TU, e `iso(jd)` escreve o instante completo como texto `YYYY-MM-DDTHH:MM:SS`:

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

As três são o inverso exato de `jd()`: `jd()` sobre o que `date()` devolve volta a ser o JD original. A mudança de calendário de 1582-10-15 está tratada: os JD a partir de `2299160.5` leem-se como datas gregorianas, os anteriores como julianas, e `iso(0)` é a própria época, `-4712-01-01T12:00:00`. `time()` arredonda ao segundo mais próximo; `iso()` deixa meio segundo passar para o dia seguinte, para que a data-hora permaneça fiel ao instante. JD abaixo de `0` está fora do intervalo do calendário e gera um erro de domínio.
local em horas para uma longitude leste em graus.

**Horas, minutos e segundos.** `hms2deg(h, m, s)` converte ascensão reta
em graus, `dms2deg(d, m, s)` um ângulo sexagesimal, e `deg2hms(x)` /
`deg2dms(x)` escrevem um ângulo de volta como texto:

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

**O céu, quantificado.** Dê a cada função um número de corpo: Mercúrio 1,
Vénus 2, Marte 4, Júpiter 5, Saturno 6, Urano 7, Neptuno 8, Plutão 9,
Sol 10, Lua 11 (a Terra é 3, a observadora, nunca um alvo).

| Função | Significado |
|---|---|
| `ra(b, jd)`, `decl(b, jd)` | ascensão reta e declinação geocêntricas (graus) |
| `dist(b, jd)` | distância em UA |
| `alt(b, jd, lat, lon)`, `az(b, jd, lat, lon)` | altitude e azimute topocêntricos (graus, verdadeiros) |
| `rise(b, jd, lat, lon)`, `set(...)`, `transit(...)` | eventos do dia solar local, como datas julianas |
| `mag(b, jd)` | magnitude aparente |
| `phase(b, jd)`, `illum(b, jd)` | ângulo de fase (graus) e fração iluminada |
| `diam(b, jd)` | diâmetro angular (graus) |
| `satx(5, s, jd)`, `saty(5, s, jd)`, `satz(5, s, jd)` | uma lua de Júpiter (s 1-4: Io, Europa, Ganymede, Callisto) ou de Saturno (s 1-8: Mimas, Enceladus, Tethys, Dione, Rhea, Titan, Hyperion, Iapetus), em raios do planeta (x oeste, y norte, z para você) |
| `satsep(5, s, jd)` | separação da lua ao centro do planeta, em segundos de arco |
| `satphen(5, s, jd)` | estado da lua: 0 visível, 1 trânsito, 2 ocultada, 3 em eclipse, 4 trânsito de sombra |

```epher
decl(10, jd(2000, 6, 21, 1.8))
```

```text
23.437882351
```

Os restantes acessores em ação, um exemplo de cada (as datas usam Greenwich, 51.4779 N, 0 E):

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

rise, set e transit respondem em dias julianos; `iso()` (acima) lê-os de volta:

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

Latitudes e longitudes são graus, leste positivo. As posições são
geocêntricas salvo observador dado. Plutão usa uma órbita aproximada,
honesta a cerca de um minuto de arco, muito abaixo da precisão dos outros
corpos; eclipses e pesquisas de conjunções não estão incluídos.

**Ótica e luz.** `kepler(M, e)` resolve a equação de Kepler, `airmass(alt)`
é a massa de ar sec(z), `dawes(d)` é o poder de resolução de uma abertura
de d milímetros em segundos de arco, e `dist_mod(mu)` converte um módulo
de distância em parsecs.

`mag2jy(m)` e `jy2mag(f)` convertem entre magnitude e densidade de fluxo:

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

**Estações.** `march_equinox(year)`, `june_solstice(year)`,
`september_equinox(year)` e `december_solstice(year)` devolvem a data
juliana de cada mudança de estação:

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

**O sistema solar em 3D.** O comando `solar3d` desenha todo o sistema:
o Sol e os nove planetas (Mercúrio a Neptuno, e Plutão), cada órbita como
uma curva, cada planeta como um ponto, com um rasto esbatido que mostra
onde esteve e em que direção se move. A Lua não é desenhada: a esta escala
fica sobre a Terra a um pixel de distância. A linha por baixo do título
nomeia o instante que está a ver, como data e hora UTC com o dia juliano
ao lado (`2020-07-01 00:00 UTC · JD 2459031.5`), e acompanha o controlo
deslizante de tempo enquanto se move:

```epher
solar3d jd(2020, 7, 1)
```

Cada painel solar tem um controlo deslizante de tempo. Se o tempo for
uma constante que pode ajustar, o controlo é essa constante: dê o tempo
como `const t = now(); solar3d t` e prima o botão de reprodução para ver
os planetas mover-se. Um tempo literal como `solar3d jd(2020, 7, 1)` ou
`solar3d now()` recebe um controlo próprio, rotulado `t`, ligado ao
instante desenhado: arraste-o ou reproduza-o e a cena move-se, enquanto a
sua expressão permanece no histórico exatamente como a escreveu. O valor
do controlo lê-se como a mesma data e dia juliano, e a sua pista fica
parada enquanto arrasta (um arrasto move a data em proporção ao ponteiro;
a pista só se recentra quando o painel muda: uma nova expressão, uma
alteração na legenda, uma predefinição, uma mudança de varredura ou o
início da reprodução). O controlo **Sweep** por baixo do controlo de tempo
escolhe o que um ciclo de reprodução cobre: **Inner** é uma órbita de
Marte, **Giants** uma de Júpiter, **All** a órbita mais exterior no ecrã,
para poder ver os planetas interiores a viajar com o sistema inteiro à
vista. Começa em **All** e mostra qual a banda em vigor; uma nova
expressão solar ou **Clear graph** repõe-no em **All**.

O Sol é sempre mostrado e não tem caixa de verificação; é desenhado em
último, para que os planetas nunca o tapem. Desmarque um planeta na
legenda para esconder a sua órbita, rasto e ponto (a moldura reajusta-se
ao que resta, e uma varredura **All** acompanha), ou use os botões **Show**
ao lado da legenda: **Inner** mostra de Mercúrio a Marte, **Giants** de
Júpiter a Neptuno, **All** todos os planetas incluindo Plutão. Os pontos
mantêm o tamanho em todos os zooms (os planetas 4 pixels, o Sol 6), por
isso ampliar abre as órbitas em vez de aumentar os planetas. Arraste ou
use as setas para rodar, `clear` para esvaziar e `solar3d save file.svg`
para exportar o que o painel mostra, sem os planetas ocultos, na TUI como
nas aplicações. A linha por baixo do gráfico diz o mesmo em resumo:
arraste para rodar, roda ou pinça para ampliar, setas para rodar, desmarque
um planeta para o ocultar, a varredura escolhe o que um ciclo de
reprodução cobre, e o botão de reprodução põe o controlo do tempo a
correr.

A efeméride é calculada pelo crate solar-ephemeris
(github.com/Protonmatter/sol), validado contra o JPL Horizons; obrigado ao
seu autor. A precisão é de classe arcsecond para o Sol, a Lua e os
planetas ao longo de cerca de 5000 anos em torno do presente.
**Rotações: quatérnios.** Um quatérnio é um número de quatro partes que transporta uma rotação. epher dá aos quatérnios o tratamento completo na secção 1.30: a álgebra, o mapa de rotação, as matrizes de rotação, slerp e os nomes reservados `j` e `k`. A parte astronómica da história é o horizonte: `qeq2hor` mais abaixo gira um vetor unitário equatorial para o referencial do observador, por isso uma única rotação leva uma estrela da ascensão reta e da declinação à altura e ao azimute.

**O horizonte como rotação.** `qeq2hor(jd, lat, lon)` dá o quatérnio que
gira um vetor unitário equatorial para o referencial horizontal do
observador, cujos eixos são leste, norte e cima. Uma estrela é um vetor
unitário construído com seu `ra` e `decl`; gire-o e leia a altura e o
azimute, e eles coincidem com `alt`/`az` (ao segundo de arco para uma
estrela ou planeta; para a Lua use `alt`/`az`, porque sua paralaxe é
quase um grau):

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

As duas diferenças são da ordem do segundo de arco; a paralaxe do Sol
(8,8 segundos de arco) é o termo maior, por isso uma estrela coincide
até o arredondamento. Constantes e funções estão na
[referência](../../reference/#9-built-in-constants).


### 1.30 Quatérnios

Um quatérnio é um número de quatro partes, escrito `w + xi + yj + zk` com a
parte escalar primeiro. Estende os números complexos (secção 1.18): onde um
valor complexo tem uma só unidade, `i`, um quatérnio tem três, `i`, `j` e
`k`, por isso a soma de quatro termos é um único literal:

```epher
1 + 2i + 3j + 4k
```

```text
1 + 2i + 3j + 4k
```

`quaternion(w, x, y, z)` escreve o mesmo valor, com as partes por ordem:

```epher
quaternion(1, 2, 3, 4)
```

```text
1 + 2i + 3j + 4k
```

As partes voltam para fora com `re`, `im`, `qw`, `qx`, `qy` e `qz`:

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

O ecrã fica curto onde pode: um quatérnio sem parte vetorial mostra-se como
um número simples, e um sem parte escalar mostra-se sem ela.

```epher
qw(1 + 2i + 3j + 4k)
ln(qaxis({0, 0, 1}, 90 deg))
```

```text
1
0.785398163397k
```

(O logaritmo explica-se mais abaixo.)

**A álgebra.** A multiplicação é a de Hamilton: cada unidade elevada ao
quadrado dá -1, e unidades diferentes anticomutam, `i * j = k` enquanto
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

Os números reais e os valores complexos participam diretamente; a resposta
é um quatérnio. As quantidades, as listas, as matrizes e os tipos numéricos
exatos não se convertem em quatérnios.

```epher
2 * (1 + 2i + 3j + 4k)
(1 + 2i) * quaternion(0, 0, 0, 1)
```

```text
2 + 4i + 6j + 8k
-2j + k
```

Um hábito a aprender: as unidades ligam-se ao seu número como na álgebra,
por isso em `4k * q` a multiplicação acontece antes de a cadeia de `+`
acabar. Só a parte `4k` encontra o `q`:

```epher
1 + 2i + 3j + 4k * quaternion(2, 0, 0, 1)
(1 + 2i + 3j + 4k) * quaternion(2, 0, 0, 1)
```

```text
-3 + 2i + 3j + 8k
-2 + 7i + 4j + 9k
```

Ponha o literal inteiro entre parênteses quando quer o produto inteiro. É
a mesma regra que o Python usa para os seus literais complexos.

O resto do estojo são o conjugado, o módulo, o quatérnio unitário, o
inverso e a divisão (que multiplica pelo inverso):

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

`q * qinv(q)` dá 1 salvo o arredondamento de vírgula flutuante, porque o
inverso divide pelo módulo ao quadrado. A igualdade compara parte a parte;
não há ordem entre quatérnios, e `q == 3` é um erro de tipos, não falso.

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

**Os quatérnios transportam rotações.** Um quatérnio unitário codifica uma
rotação de um ângulo em torno de um eixo. `qaxis(axis, angle)` constrói a
rotação: o eixo é uma lista de 3 elementos, o ângulo está em radianos e
`90 deg` converte graus. `qrot(q, v)` gira o vetor de 3 elementos `v` por
`q`; `q * {1, 0, 0}` é recusado, porque a rotação passa pelo nome:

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

A primeira coordenada minúscula é arredondamento de vírgula flutuante, não
uma resposta errada: `cos(45 deg)` não é uma fração binária exata.

Multiplicar quatérnios compõe rotações, a da direita primeiro: em
`qrot(p * q, v)`, `q` gira `v`, e depois `p` gira o resultado:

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

A `{1, 0, 0}` a rotação em torno de `x` não o toca e ele aterra em `y`;
`{0, 0, 1}` a rotação em `x` leva-o a `-y` e depois a rotação em `z`
leva-o a `x`.

Toda a rotação tem dois nomes: `q` e `-q` são a mesma rotação. `qangle`
responde um ângulo em `0..2pi`, por isso os dois nomes leem-se como `t` e
`2pi - t`:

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

`q2m` e `m2q` fazem a ponte para a matriz de rotação 3x3. A ponte segue a
convenção do SPICE, e `m2q` responde sempre o representante cuja parte
escalar não é negativa:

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

Uma rotação de 120 graus em torno da diagonal leva `x` a `y` a `z`, por
isso a matriz é uma permutação da identidade (salvo o arredondamento).

**Exponencial, logaritmo e potências.** Para um quatérnio unitário, `exp`
e `ln` são o mapa de rotação: `exp(u * a)` é o quatérnio
`cos(a) + u * sin(a)`, e `ln` vai pelo outro caminho e responde o eixo
`u` vezes o ângulo codificado. `exp(quaternion(0, 0, 0, pi / 2))` é a
codificação de um quarto de rotação, `k`, e `ln` de uma rotação de 90
graus responde o eixo vezes 45 graus:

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

`sqrt` corta a rotação ao meio, `^` com um número inteiro repete-a, e
`exp(ln(q))` volta exatamente:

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

A raiz da rotação de 90 graus é a rotação de 45 graus, e o cubo da rotação
de 30 graus dá a rotação de 90 graus.

`log` continua em base 10, também com quatérnios: é `ln(q)` dividido por
`ln(10)`, parte a parte. Use `ln` para o mapa de rotação e `log` quando
quiser o logaritmo decimal:

```epher
log(qaxis({0, 0, 1}, 90 deg))
```

```text
0.34109408846k
```

A família trigonométrica (`sin`, `cos` e companhia) recusa os quatérnios.

**Interpolação: qslerp.** `qslerp(q1, q2, t)` percorre o caminho mais
curto entre duas rotações na esfera dos quatérnios unitários: `t = 0`
responde `q1`, `t = 1` responde `q2`, e os valores fora de `[0, 1]`
continuam a andar pelo mesmo círculo máximo:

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

O primeiro é a rotação a meio do caminho, 45 graus em torno de `z`; o
segundo é a rotação de 60 graus entre 30 e 90; o terceiro continua 20 por
cento para além do fim de 90 graus, até 108 graus.

Os nomes `i`, `j` e `k` são reservados e nunca podem ser reatribuídos
(secção 1.5). Um parâmetro de função chamado `k` continua a ser seu: a
reserva protege as unidades, não o seu vocabulário.

Os quatérnios dão que fazer na secção de astronomia: `qeq2hor`
(secção 1.29) constrói a rotação do equador ao horizonte, por isso uma
única rotação leva uma estrela da ascensão reta e da declinação à altura
e ao azimute.

### 1.31 Finanças

O epher fala de dinheiro tão bem como fala de astronomia: um
resolutor de valor do dinheiro no tempo, amortização de empréstimos,
juros e análise de fluxo de caixa, tudo sem ligação. Tudo nesta
secção devolve números simples, não cadeias de moeda: as respostas
são agnósticas quanto à moeda e voltam directo à aritmética. As taxas
são sempre por período e em forma de fração: `0.08/12` é uma taxa
anual de 8% cobrada mensalmente, e `0.01` é 1% (o sufixo `%` do 1.2
também serve: `6 * 100%` é 0.06).

**A convenção de sinais.** O resolutor segue o padrão das
calculadoras (TI): o dinheiro que paga é negativo, o que recebe é
positivo. Num empréstimo que contraiu, a entrega é negativa e as
prestações são positivas; num plano de poupança, os depósitos são
negativos e o pecúlio que recolhe é positivo. Um conjunto coerente de
cinco campos zera o saldo:

```text
pv*(1+r)^n + pmt*(1+r*begin)*((1+r)^n - 1)/r + fv = 0
```

Sinais trocados (empréstimo e prestações ambos negativos) lêem-se
como «o dinheiro nunca fecha», e o resolutor responde com um erro de
domínio em vez de um número sem sentido.

**Os cinco campos em palavras simples.** As letras vêm da tradição
das calculadoras; vale explicá-las uma vez. Um período é um passo do
problema: um mês num empréstimo mensal, um ano num anual. A taxa
escreve-se `r` em todo este guia, nunca `i` - `i` é a unidade
imaginária (1.18):

| Campo | Palavras simples |
|---|---|
| `n` | o número de períodos: quantos pagamentos ou passos de capitalização há. Um empréstimo de 30 anos cobrado mensalmente corre n = 360 períodos. |
| `r` | a taxa de juros por período, como fração (0.01 é 1 %). Uma taxa anual de 8 % cobrada mensalmente é r = 0.08/12. |
| `pv` | o valor presente: o que o empréstimo ou a soma vale hoje - o montante recebido, ou o preço pago agora. |
| `pmt` | a prestação: a quantidade fixa que muda de mãos a cada período. |
| `fv` | o valor final: o saldo quando o último período termina. 0 num empréstimo pago; a meta de poupança num plano. |
| `begin` | 0 quando os pagamentos caem no fim de cada período (o padrão), 1 no início (renda, a maioria dos salários). |

**O resolutor do valor do dinheiro no tempo.** Cinco funções
respondem um campo dados os outros quatro. Cada nome diz que campo
responde:

| Função | Responde |
|---|---|
| `tvm_pmt(n, r, pv, fv)` | a prestação |
| `tvm_n(r, pv, pmt, fv)` | o número de períodos |
| `tvm_i(n, pv, pmt, fv)` | a taxa por período (o único nome que mantém a letra antiga; a taxa em si é sempre `r`) |
| `tvm_pv(n, r, pmt, fv)` | o valor presente |
| `tvm_fv(n, r, pv, pmt)` | o valor final |

A hipoteca clássica de 8%: 360 prestações mensais de 733.76 sobre um
empréstimo de 100,000:

```epher
tvm_pmt(360, 0.08/12, -100000, 0)
```

```text
733.764573879
```

Os juros de toda a vida são a prestação vezes o número de prestações
menos o empréstimo:

```epher
tvm_pmt(360, 0.08/12, -100000, 0) * 360 - 100000
```

```text
164155.246597
```

`tvm_i` lê a taxa de volta a partir de uma prestação anunciada
(ligeiramente abaixo de 8%/12, porque 733.76 está arredondado):

```epher
tvm_i(360, -100000, 733.76, 0)
```

```text
0.00666661199068
```

`tvm_n` responde «quanto tempo». A pagar 900 por mês em vez do
mínimo:

```epher
tvm_n(0.08/12, -100000, 900, 0)
```

```text
203.163223431
```

Cerca de 203 meses em vez de 360. E a oferta do banco verifica-se a
si própria: um empréstimo de 100,000 a 5% com 536.82 por mês são
realmente 30 anos:

```epher
tvm_n(0.05/12, 100000, -536.82, 0)
```

```text
360.002521488
```

(Repare nos sinais invertidos: aqui o empréstimo é dinheiro
recebido, logo positivo, e as prestações são negativas.)

`tvm_fv` faz crescer um plano de poupança: 200 por mês durante 40
anos a 6%:

```epher
tvm_fv(480, 0.06/12, 0, -200)
```

```text
398298.146866
```

`tvm_pv` dá preço a um fluxo de pagamentos: o que um fundo deve
ter hoje para pagar 1,500 por mês durante 20 anos a 5%:

```epher
tvm_pv(240, 0.05/12, 1500, 0)
```

```text
-227287.969611
```

A resposta é negativa porque comprar o fundo é dinheiro que sai
hoje. No outro sentido, quanto guardar por mês para chegar a uma
meta, pergunta-se a `tvm_pmt` com a meta em `fv`: 50,000 em dez
anos a 5% custam 322 por mês:

```epher
tvm_pmt(120, 0.05/12, 0, -50000)
```

```text
321.994242862
```

Cada uma das cinco aceita um último argumento opcional `begin`: 0
significa pagamentos no fim de cada período (a predefinição), 1 no
início (anuidade antecipada, a renda, a maioria dos salários).
Pagamentos no início do período rendem juros um período a mais, por
isso a prestação da hipoteca baixa um pouco:

```epher
tvm_pmt(360, 0.08/12, -100000, 0, 1)
```

```text
728.90520584
```

A procura de taxas cobre até 100% por período e a de prazos até dez
milhões de períodos; um problema fora desses intervalos (ou um padrão
de sinais que nunca fecha) reporta um erro de domínio que diz o que
tentou.

**Amortização.** `amort(p, r, n, k)` é o saldo remanescente depois de
feitos k pagamentos do empréstimo: `p` é o principal (o montante
recebido), `r` a taxa por período, `n` o número total de pagamentos
do empréstimo, `k` quantos estão feitos. Um empréstimo novo (k = 0)
mostra o principal, um pago (k = n) zero:

```epher
amort(100000, 0.08/12, 360, 120)
```

```text
87724.7039064
```

Ao fim de dez anos da hipoteca de 8%, ainda se devem 87,725. Um
ciclo (1.10) transforma isso na tabela de amortização, uma linha a
cada cinco anos:

```epher
for k in 0 to 360 step 60 do amort(100000, 0.08/12, 360, k)
```

```text
{100000, 95069.8567174, 87724.7039064, 76781.5595143, 60477.9628062, 36188.1192209, 0}
```

**Juros.** `simple_interest(p, r, t)` é `p*r*t` e
`compound_interest(p, r, n)` é `p*(1+r)^n - p`; `p` é o principal,
`r` a taxa (a anual no primeiro, a por período no segundo), `t` os
anos e `n` os períodos. Ambos respondem com os juros ganhos, não com
o saldo:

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

O saldo em si é aritmética simples, e é esse o ponto dos números
simples:

```epher
1000 * 1.05 ^ 2
```

```text
1102.5
```

Duas taxas do dia-a-dia, construídas da mesma forma. A taxa efetiva
anual de uma taxa nominal de 6% capitalizada mensalmente, e o tempo
de duplicação da regra dos 72 a 6%:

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

**Análise de fluxo de caixa.** `npv(r, flows)` desconta uma lista de
fluxos de caixa à taxa `r` por período: `flows[1]` é o desembolso de hoje e o
resto chega separado por um período. `irr(flows)` encontra a taxa em
que o valor atual líquido é zero. Pagar 100 hoje e receber 60 em
cada um dos próximos dois anos:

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

O investimento rende 13,07%. (`500/121` é a visualização em fração
exata do epher, 1.14: o valor cujo decimal se repete; `dec(500/121)`
escreve 4.13223140496.) A regra de decisão: aceite o projeto quando
o `npv` à sua taxa mínima é positivo, ou seja, quando o `irr` vence
a taxa mínima. Com uma taxa mínima de 15%, este falha:

```epher
npv(0.15, {-100, 60, 60})
```

```text
-1300/529
```

Uma lista de fluxos cujos termos nunca mudam de sinal não tem uma
taxa com sentido; o `irr` reporta um erro de domínio nesses casos.

**Frases de um dia normal.** A taxa de crescimento anual composta de
um investimento que passou de 1,000 para 2,400 em cinco anos, e o
rendimento real de 7% nominal contra 2% de inflação (de novo a
visualização em fração exata; `dec(5/102)` dá 0.0490196078431):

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

A coleção de scripts traz 42 scripts de finanças prontos a usar
sobre estas dez funções, quatro pastas: juros, investimento,
empréstimos e poupança, cada um com uma transcrição verificada
contra o motor (scripts.html lista-os com resumos de uma linha).

## 2. A aplicação web (PWA)

### 2.1 Abri-la

A aplicação web está em:

```text
https://epher.org/pwa/
```

Não é necessária qualquer instalação. Funciona em qualquer navegador
moderno, num computador, telemóvel ou tablet.

Este guia também está integrado na aplicação: abra **Help → In-app user guide**
na barra de menu (toque em **☰** num telemóvel) para o ler dentro da
aplicação, no idioma atual da aplicação. Toque num exemplo desse guia
para o carregar no campo de entrada. **Ajuda → Constantes** abre o explorador de constantes: todas as constantes agrupadas (Matemática, Astronomia, Física, Química), cada uma com o seu valor e uma breve descrição; toque numa para inserir o nome no campo de entrada, e a caixa de pesquisa filtra a lista.

### 2.2 O seu primeiro cálculo

1. Clique no campo de texto (já vem focado quando a página carrega).
2. Escreva uma expressão, por exemplo `2 + 3 * 4`.
3. Prima **Enter** ou clique no botão **=**.

O resultado aparece em texto grande por baixo do campo. Tudo o que está no
capítulo 1 funciona aqui, incluindo variáveis, funções e scripts. Quando
Uma resposta curta e única fica nessa linha. Uma resposta mais longa - a
saída de um script com várias respostas, uma tabela, um número longo -
aparece no painel de resultados, o painel que também mostra gráficos,
com uma resposta por linha; no telefone o painel desliza para a vista
por si próprio. À esquerda da resposta está um ícone de copiar: prima-o e os valores da resposta vão para a área de transferência, um por linha; as respostas longas do painel de resultados copiam-se da mesma forma. O próprio painel também se lê bem: os ecos de configuração de um script ficam esmaecidos sob os resultados rotulados, a última linha rotulada carrega o peso da resposta, matrizes viram grades alinhadas, veredictos recebem um visto, e o botão de números curtos mostra os valores com seis algarismos significativos (o valor completo ao passar o mouse); copiar sempre envia os valores como estão.

Enquanto escreve um nome, aparece uma lista de sugestões por baixo do campo: as setas movem o realce, **Enter** ou **Tab** aceita, **Esc** fecha, e um clique aceita sem sair do teclado. Cada sugestão traz uma breve descrição da função ou constante. **F1** mostra a mesma descrição da palavra sob o cursor, na barra de dicas acima do teclado. Se o primeiro que escreve num campo vazio for um operador (`+ - * / ^ % !`), o epher insere `ans` por si, e a linha continua a partir da resposta anterior.

O teclado no ecrã escreve por si, exatamente como se tivesse premido as teclas. Os seus grupos cobrem toda a linguagem: `123` dígitos e operadores, `trig`, `ƒ` funções, `nΣ` números e estatística, `data` matrizes, listas e cadeias (o grupo que escreve `[[1, 2], [3, 4]]`, `{1, 2, 3}` e `"text"`), `0x` conversões e bases, `dist` famílias de regressão e distribuição, `$` finanças, `π∇` constantes e comandos de gráfico, e `☉` astronomia (o único grupo que desliza). Todas as funções deste guia estão numa tecla. Ative **key hints** (o botão **?**) para legendas em todas as teclas, ou descanse numa tecla para ler o que ela faz.

O menu **Ajustes** (o ícone de engrenagem, ou **☰ → Ajustes** no celular) tem três grupos. **Tema** e **Idioma** fazem o que os nomes dizem. **Resultados** define como as respostas aparecem: frações exatas (ligadas por padrão, então `1 / 3` aparece como `1/3`), a notação (Auto, científica ou engenharia) e separadores de milhares. São só ajustes de exibição; os valores continuam números comuns.

### 2.3 Histórico

Cada cálculo é adicionado à lista de histórico por baixo do resultado, para
poder recuar e ver o que fez. As entradas mais recentes aparecem no topo,
e o ícone do cesto de papel à esquerda do título **Histórico** esvazia-a
(no terminal, Ctrl+L ou um clique no mesmo ícone). O histórico é
mantido enquanto a página estiver aberta. Executar novamente a mesma linha
seguida não adiciona uma segunda cópia, e a lista mantém as 1.000 linhas
mais recentes. Para esvaziá-lo pelo teclado em qualquer superfície, escreva
`clear history`; as suas funções, constantes e variáveis ficam (é isso que
`reset` esquece, e `reset` mantém o histórico).

Cada entrada fica entre linhas finas: uma expressão de uma linha é uma fila, e um script de várias linhas é uma entrada que mostra todas as suas linhas. Clique numa entrada para a voltar a carregar no campo de entrada e executá-la de novo.

Com o campo de entrada vazio, as teclas de seta percorrem o histórico:
**↓** carrega a entrada mais recente, **↓** de novo a anterior, e **↑**
volta em direção à mais recente. A linha realçada na lista mostra onde
você está, e **↑** a partir da entrada mais recente esvazia o campo. O
percurso termina assim que você edita o texto, e as setas voltam a mover
o cursor.

### 2.4 Gráficos

Escreva `graph` seguido de uma expressão e prima **Enter**:

```epher
graph x ^ 2
```

O epher desenha a curva y = f(x) de x = −10 a x = 10 por baixo da
entrada, numa grelha com eixos legendados. Pode desenhar o gráfico de
qualquer expressão, incluindo as suas próprias funções:

```epher
def f(x) = x ^ 3
graph f(x)
```

Cada linha `graph` acrescenta outra curva ao mesmo gráfico, cada uma com
a sua cor. As curvas são todas sólidas, e a legenda e as legendas
no gráfico são o que as distingue sem cor.
`graph clear` esvazia o gráfico, e um botão **Clear graph** no topo
do painel do gráfico faz o mesmo para curvas e superfícies 3D em
conjunto. A TUI mantém o comando no seu menu **Graph**.

No topo do painel de gráficos, ao lado de **Clear graph**,
**Copy SVG** e **Save PNG**, a barra de ferramentas permite ocultar a
lista de pontos de interesse e os pontos destacados desenhados no
próprio gráfico. Mesmo por cima de cada gráfico há uma faixa de
controles nomeados por um ícone, com as palavras na respetiva dica:
espessura da linha (0 a 4 em passos de 0.1 para curvas 2D, 0 a 0.4 em
passos de 0.05 para gráficos 3D, com 0.2 por omissão - só é mostrado o
do tipo em vista, e cada tipo lembra o seu próprio valor), além do zoom
em todos os gráficos e, nas vistas 3D e solar, a velocidade de rotação
horizontal e vertical. Premir o ícone de um controle repõe esse controle
no seu valor por omissão. Cada entrada da legenda tem uma caixa de
verificação, marcada por omissão: desmarcá-la esconde uma curva, uma
superfície 3D, uma curva espacial ou um planeta do gráfico, dos seus
pontos de interesse e da exportação SVG (o Sol é a única entrada sem caixa
de verificação: é sempre mostrado).

```epher
graph x ^ 2
graph x ^ 3
```

Os pontos onde a expressão não tem valor (uma divisão por zero, por
exemplo) são ignorados, deixando um intervalo na curva. Um salto que é
na verdade uma assíntota vertical nunca é desenhado como linha de ligação.

#### 2.4.1 O que pode desenhar

Um domínio à sua escolha:

```epher
graph sin(x) from 0 to 2*pi
```

Curvas paramétricas (t vai de 0 a 2π):

```epher
graph param 2*cos(t), 3*sin(t)
```

Curvas polares:

```epher
graph polar 1 + cos(theta)
```

Regiões: `y <` sombreia a área por baixo da curva, `y >` sombreia por cima:

```epher
graph y < x ^ 2
```
#### 2.4.2 Ler o gráfico

**Rastrear:** mova o ponteiro sobre o gráfico, ou foque-o e prima as
teclas de seta. O ponto mais próximo de uma curva é marcado, com as
suas coordenadas anunciadas por baixo do gráfico.

**Pontos de interesse:** após cada comando graph o epher encontra as
raízes e os extremos de cada curva e as interseções entre curvas,
marca-os no gráfico e lista-os por baixo:

```text
root (-1, 0)   minimum (0, 0)   root (1, 0)
```

**Tabelas:** o comando `table` imprime uma tabela de valores (as linhas
onde a expressão não tem valor ficam em branco):

Uma cláusula opcional `derivative <expressão>` acrescenta uma
terceira coluna, a derivada numérica dessa expressão em cada x:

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

As células da tabela seguem os ajustes de resultados: com as
frações exatas ativadas (predefinição), um valor que é uma fração
simples mostra-se como tal, `table x / 3 from 0 to 1 points 4`
lista `1/3` em vez de `0.333`.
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

Mais duas cláusulas cobrem o resto do trabalho. `values <lista>` toma a coluna x de uma lista de dados em vez de uma malha uniforme: entregue os seus dados e veja-os transformados:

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

E `exact` / `approx` forçam a exibição das células para uma tabela: `exact` mostra frações simples onde couberem, `approx` mostra decimais; cada um sobrepõe as definições de resultados para esse único comando.

#### 2.4.3 Deslizadores e exportação

Defina uma constante, use-a num gráfico, e aparece um deslizador por
baixo do gráfico. Arraste-o (ou mova-o com as teclas de seta) e todas
as curvas são redesenhadas:

```epher
const a = 1
graph a * x ^ 2
```

Todos os gráficos ampliam da mesma forma: rode a roda do rato sobre ele (ou faça um beliscão num ecrã tátil) para aumentar e diminuir, e o controle de zoom por cima do gráfico acompanha-o. Os gráficos de dados - dispersão, histograma e caixa de bigodes - ampliam exatamente como as curvas.

**Copiar SVG** copia o gráfico atual como uma imagem SVG autossuficiente
para colar em documentos. As cores vão embutidas e o fundo é
transparente, por isso fica bem em qualquer página, diapositivo ou
documento. **Guardar PNG** guarda a mesma imagem como bitmap com o dobro do tamanho, para as curvas ficarem nítidas, com o mesmo fundo transparente; a aplicação de Secretária pergunta onde guardá-la, e a do navegador guarda-a nas transferências (ou pergunta, onde o navegador o permite). As linhas de controlos e as constantes animadas ficam
diretamente por baixo do gráfico, acima da lista de pontos de interesse. Um controle animado é um verdadeiro controlo: agarre no seu indicador e arraste-o para um novo valor (agarrar pára primeiro a animação), ou mova-o com as teclas de seta enquanto estiver focado.

#### 2.4.4 Superfícies 3D

`graph3d` desenha uma superfície z = f(x, y) sobre um domínio quadrado
(−5 a 5, ou o seu `from a to b`):

```epher
graph3d x ^ 2 - y ^ 2
```

As linhas da malha mais próximas de si são desenhadas com mais força, de
modo a que a forma ganhe profundidade. Várias linhas `graph3d`
sobrepõem-se, tal como as curvas, e `graph3d clear` esvazia o gráfico.
Rode a vista arrastando, ou foque o gráfico e use as teclas de seta. A
TUI desenha a mesma superfície como uma malha de arame em ASCII, que
roda com as teclas de seta.

Curvas espaciais traçam-se com `param`: `graph3d param cos(t), sin(t), t` desenha uma hélice sobre o intervalo de t que der (`from 0 to 6.28318`), ou de 0 a 2pi por omissão. Mesmo painel, mesma rotação, zoom e animação.
#### 2.4.5 Animação

Cada deslizador tem um botão de reprodução. Ele faz a sua constante
percorrer o intervalo do deslizador e recomeçar do início: o indicador
percorre a pista toda e volta ao princípio quando chega ao fim. É a forma
habitual de as calculadoras animarem: anima-se um parâmetro e tudo o que
o usa move-se. Prima o
botão novamente para fazer uma pausa.

Uma variável de "tempo" é apenas uma constante que anima:

```epher
const t = 0
graph sin(x - t)
```

Reproduzir o deslizador de t faz a onda viajar. As superfícies 3D animam
da mesma forma. Defina primeiro uma constante e depois reproduza o seu
deslizador:

```epher
const a = 1
graph3d sin(a * (x ^ 2 + y ^ 2)) from -3 to 3
```

Na TUI, a barra de espaço inicia e para a animação.

### 2.5 Instalá-la e usá-la offline

A aplicação web é uma *aplicação web progressiva*: após uma visita,
funciona totalmente offline e pode instalá-la como uma aplicação normal.

- **Chrome, Edge ou Android:** clique no ícone de instalação na barra de
  endereço (ou em *Instalar aplicação* no menu do navegador) e confirme.
- **iPhone / iPad (Safari):** toque em **Partilhar** → **Adicionar ao ecrã
  principal**.
- **Outros navegadores:** procure *Instalar* ou *Adicionar ao ecrã
  principal* no menu.

Depois de instalada, abra-a a partir do ecrã principal ou da lista de
aplicações. Abre instantaneamente, mesmo sem ligação à internet.

### 2.6 O que a aplicação web não faz

A aplicação web mantém o seu trabalho na sessão atual: avalia expressões,
desenha os seus gráficos (secção 2.4) e mantém um histórico. Os comandos
**save**, **save script** e **language** funcionam nas versões de
ambiente de trabalho, linha de comandos e terminal (capítulos 3, 4 e 5)
. Na aplicação web respondem com uma nota a dizer que guardar funciona
nessas versões. A sua atividade recente é
lembrada: o histórico, as suas variáveis e funções e a última resposta
sobrevivem ao fecho da aplicação, guardados apenas neste navegador.

## 3. A aplicação de ambiente de trabalho

A aplicação de ambiente de trabalho é uma janela normal à volta da mesma
aplicação web. Tudo o que está no capítulo 2 se aplica; a única diferença é
a forma de a instalar e iniciar.

### 3.1 Instalar

Descarregue um instalador para o seu sistema a partir do site do epher:

- **Windows:** execute `epher-windows-x86_64.exe`. O instalador coloca o
  `epher` no seu PATH. Abra uma nova janela de CMD ou PowerShell e
  `epher "2 + 2"` funciona. Como a compilação não está assinada, escolha
  *Mais informações* → *Executar mesmo assim* no primeiro arranque.
- **macOS:** abra `epher-macos-aarch64.dmg` e arraste o epher para
  Aplicações. Como a compilação não está assinada, o macOS pode bloquear o
  primeiro arranque: permita a aplicação através de *Abrir mesmo assim* em
  Definições → *Privacidade e Segurança*.
- **Linux (Debian/Ubuntu):** o pacote `.deb`

```sh
sudo apt install ./epher-linux-x86_64.deb
```

- **Linux (Fedora/RHEL):** o pacote `.rpm`

```sh
sudo dnf install ./epher-linux-x86_64.rpm
```

- **Linux (qualquer distribuição, incluindo Arch):** o AppImage. Torne-o
  executável e execute-o:

```sh
chmod +x epher-linux-x86_64.AppImage
./epher-linux-x86_64.AppImage
```

**Ou instale a partir de um repositório ou loja**: as atualizações chegam
pelo seu gestor de pacotes. Em Debian/Ubuntu:

```sh
curl -fsSL https://epher.org/apt/KEY.gpg | sudo tee /etc/apt/keyrings/epher.gpg >/dev/null
curl -fsSL https://epher.org/epher.sources | sudo tee /etc/apt/sources.list.d/epher.sources >/dev/null
sudo apt update && sudo apt install epher
```

Em Fedora:

```sh
curl -fsSL https://epher.org/epher.repo | sudo tee /etc/yum.repos.d/epher.repo >/dev/null
sudo dnf install epher
```

Há compilações ARM64 do `.deb`, do `.rpm` e do AppImage na página de descargas.

Cada instalador contém o epher *completo*: a aplicação de ambiente de
trabalho, a linha de comandos (capítulo 4) e a interface de terminal
(capítulo 5), no único comando `epher`. No Linux, o pacote coloca o
`epher` em `/usr/bin`.

### 3.2 Usá-la

Inicie o epher como qualquer outra aplicação. Obtém uma janela com a mesma
interface da aplicação web: escreva uma expressão, prima **Enter** ou
clique em **=** e leia o resultado. Os gráficos também funcionam aqui.
`graph x ^ 2` desenha na janela (capítulo 2.4). A janela pode ser
redimensionada livremente. A barra de menu inclui
**Help → In-app user guide**, o mesmo guia desta página, com exemplos que
se carregam com um toque.

Também pode abri-la a partir de um terminal: um `epher` simples (ou
`epher gui`) inicia a aplicação de ambiente de trabalho. No macOS, use o
botão **Install the epher command** dentro da aplicação para colocar o
`epher` no PATH do seu terminal.

### 3.3 Armazenamento: um só arquivo com a CLI e a TUI

A aplicação de ambiente de trabalho partilha o seu armazenamento com as
versões de linha de comandos e de terminal. Funções, constantes, scripts,
histórico e a preferência de idioma vivem num único lugar, `~/.epher` no
seu computador (ou `EPHER_STORE_DIR`, capítulo 4.6), e tudo o que for
guardado numa versão fica disponível nas outras:

```text
def area(w, h) = w * h
save area
```

Defina `area` na aplicação de ambiente de trabalho, guarde-a com `save`,
feche a janela. Depois abra a CLI e `area(3, 4)` funciona sem mais.
Também funciona ao contrário: as funções e os scripts que guardou na CLI
ou na TUI já lá estão quando a janela da aplicação de ambiente de trabalho
abre, incluindo variáveis definidas por scripts guardados. Os comandos
`save`, `save script` e `language` do capítulo 4 funcionam exatamente da
mesma forma aqui.

Os comandos que escreve na CLI, no REPL, na TUI ou na aplicação de
ambiente de trabalho juntam-se todos ao mesmo histórico, e a sessão
também viaja: as variáveis que define e o valor `ans` seguem-no de
uma versão para a seguinte. O armazenamento partilhado é vivo: com duas
versões abertas ao mesmo tempo, uma alteração numa reflete-se de imediato
na outra (a aplicação de ambiente de trabalho e a TUI observam o
armazenamento e atualizam-se sozinhas).

> A aplicação web no navegador é a única versão que não usa este
> armazenamento. Mantém cada sessão para si (capítulo 2.6).

## 4. A linha de comandos (CLI)

A CLI é o lado textual do mesmo programa `epher` da aplicação de ambiente
de trabalho. Tem três modos: avaliação única, scripts por pipe e uma sessão
interativa para trabalho mais longo.

Para obter ajuda a qualquer momento, execute `epher --help` (todos os
comandos, com exemplos) ou `epher help` (o manual completo; nos pacotes
Linux é a página `man epher`).

Cada instalador traz consigo toda a coleção de scripts - os mesmos que a
página de Scripts do site navega - e instala-a junto ao programa. Os
comandos de terminal que você pode copiar no site, no README dos scripts
e abaixo apontam todos para essa pasta instalada, então funcionam assim
que o epher está instalado:

```sh
# Debian, Ubuntu, Fedora (deb, rpm)
epher /usr/lib/epher/scripts/astronomy/moon/full-moons.epher

# Windows (PowerShell)
epher "$env:LOCALAPPDATA\epher\scripts\astronomy\moon\full-moons.epher"

# macOS
epher /Applications/epher.app/Contents/Resources/scripts/astronomy/moon/full-moons.epher
```

### 4.1 Cálculos únicos

Passe a expressão como argumento:

```sh
epher "2 + 3 * 4"
```

```text
14
```

Pode fazer tudo o que for uma única expressão do capítulo 1:

```sh
epher "if 3 > 2 then 10 else 20"
```

```text
10
```

Uma expressão que comece com um sinal de menos funciona diretamente:

```sh
epher "-2 + 5"
```

```text
3
```

O modo de avaliação única é para scripts, de uma única expressão até um
programa inteiro. O valor de cada instrução é impresso na sua própria linha:

```sh
epher "x = 10; x + 5"
```

```text
10
15
```

As instruções unidas por quebras de linha funcionam da mesma forma dentro
do argumento. Tudo o que está no capítulo 1 está disponível: variáveis,
funções, ciclos, tudo. As linhas partilham uma única sessão, como um
script por pipe (secção 4.2).

### 4.2 Scripts por pipe

O `epher -` lê expressões da entrada padrão, uma linha de cada vez, a
forma como as linguagens de scripting são usadas em pipelines:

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

Tudo o que está no capítulo 1 funciona, e as linhas partilham uma única
sessão: uma função definida numa linha inicial fica disponível mais tarde,
e o `save` escreve no mesmo armazenamento de sempre. Os erros são impressos
e o script continua. Uma linha pode unir várias instruções com `;`. As
quebras de linha e o `;` significam a mesma coisa em todo o lado no epher.


Um arquivo funciona do mesmo jeito: `epher plots/sine.epher` executa cada linha do arquivo em ordem e mostra cada resultado. O argumento é tratado como arquivo quando nomeia um arquivo existente e contém um `.`, `/` ou `\` - `epher x` continua avaliando o nome `x`. Dê aos arquivos de script o tipo de arquivo `.epher`: é o tipo de arquivos que a extensão do editor do epher abre com respostas ao vivo (capítulo 6), e todos os scripts que vêm com o epher o usam.
### 4.3 A sessão interativa (REPL)

Inicie-a com `epher repl`:

```sh
epher repl
```

> Um `epher` simples, sem argumentos, abre a aplicação de ambiente de
> trabalho (capítulo 3).

O epher imprime o prompt e fica à espera:

```text
epher>
```

Agora escreva qualquer coisa do capítulo 1, uma linha de cada vez. As
variáveis mantêm os seus valores entre linhas:

```text
epher> x = 5
= 5
epher> x ^ 2
= 25
```

O prompt edita-se como uma shell: as setas esquerda e direita movem-se
dentro da linha, cima e baixo percorrem as linhas anteriores (as
sessões partilham um histórico, as linhas de ontem estão a um toque da
seta para cima, cada linha volta como a expressão que escreveu, pronta a
editar e a executar de novo), Ctrl-C abandona a linha atual para um prompt
novo, Ctrl-L esvazia o histórico, e Ctrl-D termina a sessão.

O comando `table` (secção 2.4.2) também imprime aqui uma tabela de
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

As linhas `graph` também funcionam aqui: as curvas se acumulam entre
linhas, e `graph save plot.svg` grava a mesma imagem SVG que o botão
**Copiar SVG** da aplicação web produz. `graph3d save arquivo.svg`
salva uma superfície 3D da mesma forma. As mesmas linhas valem na
avaliação única e em scripts canalizados:
`epher "graph sin(x); graph save plot.svg"` é um gráfico completo em um
comando.

Cada resposta é mostrada como `= resultado`. Para sair, escreva `quit` (ou
`exit`):

```text
epher> quit
```

O seu histórico é lembrado: da próxima vez que executar `epher repl`, as
linhas da sessão anterior ainda lá estão. `clear history` esvazia-o
(Ctrl-L faz o mesmo) sem tocar nas suas funções, constantes ou variáveis guardadas.


O comando `load` executa um script - um caminho de arquivo ou o nome de um script salvo com `save script` - linha por linha, exatamente como se você o tivesse digitado:

```text
epher> load plots/sine.epher
epher> load my_setup
```
### 4.4 Guardar funções, constantes e scripts

Defina uma função e depois guarde-a:

```text
epher> def fib(n) = if n <= 1 then n else fib(n - 1) + fib(n - 2)
epher> save fib
saved fib
```

O comando `save fib` guarda a função em disco. Da próxima vez que iniciar
a sessão, `fib` já está definida:

```text
epher> fib(10)
= 55
```

As constantes guardam-se da mesma forma. `save` no nome da constante:

```text
epher> const tax = 0.2
epher> save tax
saved tax
```

Para guardar um script inteiro (a última linha que escreveu), use
`save script`:

```text
epher> x = 0; while x < 5 do x = x + 1; x
= 5
epher> save script count_to_five
saved script count_to_five
```

Os scripts guardados são executados automaticamente quando o epher inicia,
para que tudo o que definem esteja pronto para si.


Você também pode carregar um script salvo quando quiser com `load count_to_five`, ou mantê-lo como arquivo simples e rodar `load count_to_five.epher`; `epher count_to_five.epher` o executa direto da linha de comando (secção 4.2).
### 4.5 Mudar o idioma da interface

O idioma da interface é escolhido a partir dos idiomas definidos no seu
dispositivo. Para o substituir, escreva `language` seguido de um destes:
`en`, `zh-CN`, `hi`, `es`, `fr`, `ar`, `de`, `pt`:

```text
epher> language fr
language set to fr
```

A escolha fica memorizada para a próxima vez. Nota: o idioma em que
*escreve*, a linguagem de expressões, é sempre o mesmo, em qualquer
idioma de interface.

### 4.6 Onde vivem os seus dados

As funções, os scripts, o histórico e a sua escolha de idioma são guardados
numa única pasta no seu computador:

```text
~/.epher
```

Apague essa pasta para começar completamente do zero. Para usar uma
localização diferente, defina a variável de ambiente `EPHER_STORE_DIR`
antes de iniciar o epher:

```sh
EPHER_STORE_DIR=/tmp/my-epher epher repl
```

## 5. A interface de terminal (TUI)

A TUI é uma versão de ecrã inteiro da sessão interativa, dentro do seu
terminal. Faz parte do mesmo programa `epher`. Inicie-a com:

```sh
epher tui
```

### 5.1 O ecrã

O ecrã está dividido em painéis:

- **Expressão**: a caixa de entrada (em cima). Shift+Enter começa uma
  nova linha; as teclas de seta ou um clique do rato movem o cursor
  dentro do texto.
- O **resultado** atual logo por baixo.
- **Histórico**: todas as linhas que introduziu, com a respetiva resposta.
- **Gráfico**: o gráfico do comando `graph` (em baixo).
- Uma linha de sugestões mostra os atalhos de teclado.

### 5.2 Teclas

| Tecla | Ação |
|---|---|
| Escrever | adicionar à expressão no cursor |
| **Enter** | avaliar todo o script (uma entrada multilinha corre como um item do histórico) |
| **Shift+Enter** | começar uma nova linha |
| **← → ↑ ↓** | mover o cursor dentro do texto; com a entrada vazia, **↓** recupera a linha do histórico mais recente e **↑ ↓** percorrem depois a lista (a linha realçada mostra onde você está; **↑** a partir da mais recente esvazia a entrada) |
| **Esc** | limpar a linha de entrada |
| **F1** | descrever a função sob o cursor (na linha de resultado) |
| **Ctrl+C** | sair |
| **q** | sair (quando a entrada está vazia) |
| **← →** / **Shift+↑ ↓** | rodar a vista 3D (quando a entrada está vazia) |
| **Space** | iniciar/parar a animação (quando a entrada está vazia) |
| **F9** | abrir os menus (Ficheiro, Editar, Gráfico, Definições, Ajuda) |
| **Tab** | focar o teclado sempre visível (ou o histórico, a partir do teclado); trocar de grupo (**Esc** volta à escrita) |
| **Rato** | clique menus e itens de menu, células e separadores do teclado, linhas do histórico (carrega a expressão); arraste o painel do gráfico para orbitar (3D) ou mover (2D), a roda faz zoom, um duplo clique repõe a vista |
| **Ctrl+L** | limpar o histórico |

O menu **Ajuda** abre o guia integrado, a ajuda de teclas do teclado e um explorador de constantes: as constantes agrupadas, as setas escolhem uma linha, **Enter** insere o seu nome na expressão no cursor e **Esc** fecha.

Os grupos do teclado cobrem todas as funções, constantes e comandos que
a linguagem suporta, pela ordem de separadores do teclado web:
**trig**, **fn**, **num**, **data**, **dist**, **fin**, **0x**,
**var** e **astro** (o grupo de dígitos é **123**). O
grupo 0x contém as conversões exatas e de base (`frac`, `dec`,
`big`, `bin`, `oct`, `hex`) e o fatorial `!`. As setas movem
o realce, **Enter** insere o token e a **Tab** troca de grupo. Um operador no início de uma linha vazia (ou inserido pelo teclado) acrescenta `ans` antes, e a linha continua a partir da resposta anterior.

O menu **Ajustes** oferece as mesmas opções de exibição de resultados que o aplicativo web (frações exatas, notação, separadores de milhares), junto às linhas de tema e idioma.

### 5.3 Gráficos

Escreva `graph` seguido de uma expressão e prima **Enter**:

```epher
graph x ^ 2
```

O epher amostra a curva de x = −10 a x = 10 e desenha-a como um gráfico
ASCII no painel Graph; a legenda por cima do gráfico dá nome ao que está
traçado.

`graph clear` esvazia o gráfico, e o menu **Graph** faz o mesmo; o
menu **Help** abre este guia dentro da TUI (as setas fazem rolar,
**Esc** fecha). O menu **Settings** pode ocultar os pontos de interesse
listados sob o gráfico.

Pode desenhar o gráfico de qualquer expressão, incluindo as suas próprias
funções. Primeiro defina uma, depois desenhe o gráfico:

```epher
def f(x) = x ^ 3
graph f(x)
```

Cada linha `graph` acrescenta uma curva ao gráfico, desenhada com o seu
próprio símbolo (`o`, `x`, `+`, `*`); `graph clear` esvazia o gráfico.
Aplica-se a mesma gramática da aplicação web: um domínio
(`graph sin(x) from 0 to 2*pi`), curvas paramétricas
(`graph param 2*cos(t), 3*sin(t)`), curvas polares
(`graph polar 1 + cos(theta)`) e regiões (`graph y < x ^ 2` sombreia a
área por baixo da curva).

Os pontos onde a expressão não tem valor (por exemplo, divisão por zero)
são simplesmente ignorados, deixando um intervalo no gráfico. Após cada
comando graph, a TUI lista os pontos de interesse (raízes, extremos e
interseções) por baixo do gráfico. O comando `table` (secção 2.4.2)
também funciona aqui.

`graph3d x ^ 2 - y ^ 2` desenha uma superfície 3D como uma malha de
arame em ASCII. Rode-a com ← → (e Shift+↑ ↓ para a inclinação) enquanto
a entrada estiver vazia, e prima a barra de espaço para animar uma
constante de deslizador (secção 2.4.5). A linha de ajudas no fundo mostra
as indicações de rotação e espaço apenas enquanto estiver visível uma
superfície 3D ou uma curva animável, e a indicação de histórico quando a
entrada está vazia e o histórico tem uma linha.

`graph save plot.svg` grava o gráfico atual como a mesma imagem SVG que
o botão **Copiar SVG** da aplicação web produz; `graph3d
save arquivo.svg` salva a malha 3D do ângulo em que você a está vendo.

### 5.4 Guardar e persistência

A TUI partilha o armazenamento com a CLI: tudo o que for guardado numa fica
disponível na outra. As funções, os scripts, o histórico e a preferência de
idioma vivem em `~/.epher` (capítulo 4.6), e os mesmos comandos `save`,
`save script` e `language` funcionam aqui.

## 6. No seu editor e nas suas notas

A extensão do epher leva a linguagem para o editor onde já escreve: VS Code, VSCodium, Cursor, os IDE da JetBrains, Visual Studio, Neovim, Vim, Emacs, Sublime Text, Zed, Eclipse, e a aplicação de notas Obsidian. Escreve um script num arquivo e a resposta de cada instrução aparece ao lado enquanto escreve. Não há epher para instalar nem nada para carregar primeiro: o editor é a calculadora.

### 6.1 O que é

Instale a extensão (secção seguinte) e abra um arquivo cujo nome termina em `.epher`, por exemplo `triangle.epher`. Esse final é o *tipo de arquivo*, e é assim que o editor sabe que o arquivo é epher. Escreva qualquer coisa do capítulo 1, linha a linha, e as respostas vão aparecendo:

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


O epher escreve cada uma destas três respostas no fim da sua própria linha: `= 3` depois da primeira, `= 4` depois da segunda, `= 5` depois da terceira. Cinco coisas trabalham enquanto escreve:

- **Respostas ao lado das linhas.** O valor de cada instrução fica no fim da linha que o produziu, e muda assim que a linha muda.
- **Erros sublinhados.** Um erro de sintaxe fica sublinhado no token exato, e um cálculo errado mostra a mesma mensagem que a calculadora mostra (secção 1.16).
- **Assinatura ao passar o rato.** Pare sobre um nome para ver o que ele espera: uma função ou constante incorporada mostra a sua assinatura e uma breve descrição, a sua própria função mostra a sua definição, e a sua própria constante o seu valor atual.
- **Completação e trechos.** Enquanto escreve um nome, uma lista oferece as funções e constantes incorporadas, as suas próprias definições, as palavras-chave e trechos para as formas habituais: `def`, `for`, `if`, `while`, `solve`, uma lista, uma matriz.
- **Unidades coloridas como unidades.** Em `2 m` o `m` é uma unidade, não uma variável, e é colorido como tal.

### 6.2 Instalação

Instale a extensão para o seu editor como instala qualquer extensão. Os editores dividem-se em três grupos, conforme a origem do motor:

| Editores | O que instala | Depois disso |
|---|---|---|
| VS Code, VSCodium, Cursor, Visual Studio, Obsidian | A extensão ou o plugin, do seu mercado ou diretório | Nada: o motor está dentro da extensão e funciona offline |
| IDE da JetBrains, Sublime Text, Zed | A extensão, da forma como o seu editor instala extensões | A extensão transfere o servidor de linguagem uma vez, a primeira vez que abre um arquivo epher; depois tudo é local |
| Neovim, Vim, Emacs, Eclipse | O servidor de linguagem, `epher-lsp`, uma vez, e depois a configuração pronta | Diagnósticos, respostas, hover e completação seguem-se |

O *servidor de linguagem* é o pequeno programa que percebe epher; a extensão é a sua janela no editor. As instruções passo a passo para cada editor, em todos os idiomas, estão na página IDE do site:

```text
https://epher.org/ide.html
```


### 6.3 Escrever um arquivo de script

Um arquivo `.epher` é um script (secção 1.13): as suas instruções correm uma após outra desde o topo, e as mudanças de linha e `;` significam o mesmo que na calculadora. Três coisas são diferentes do campo de entrada da calculadora.

**O arquivo inteiro é um script, e corre de novo a cada alteração.** Acrescente uma linha e todas as respostas do arquivo se atualizam, porque o epher corre o arquivo de novo desde o topo. Um nome definido na linha 3 é conhecido na linha 30, e nunca antes da linha 3:

```epher
def hyp(a, b) = sqrt(a ^ 2 + b ^ 2)
hyp(3, 4)
hyp(5, 12)
```

```text
5
13
```


**Um arquivo é autossuficiente.** Começa com uma folha limpa: as funções, constantes e variáveis que guardou na calculadora não estão nele, e nada do que escreve num arquivo é guardado na calculadora (a secção 6.6 diz porquê). Tudo o que um arquivo precisa, deve defini-lo ele próprio.

**Os comentários e o formato são seus.** Tome notas como a secção 1.13 mostra, com `//` ou `#` até ao fim da linha, ou `/* ... */` à volta de um bloco que pode ocupar várias linhas. Um corpo `do ... end` também pode ocupar várias linhas, e pode indentá-lo como quiser: o epher lê a estrutura, não os espaços.

### 6.4 Executar o script inteiro

A resposta ao lado de uma linha é curta: um valor. Uma resposta longa, uma tabela, um gráfico ou toda a transcrição pertencem ao **painel de resultados**, e o painel abre-se quando executa o script. Execute um plano de empréstimo como o da secção 1.31, e uma lista de sete saldos fica ao lado de uma só linha:

```epher
// a 1,000 loan at 1% a month over a year: the balance after each payment
for k in 0 to 6 do amort(1000, 0.01, 12, k)
```

```text
{1000, 921.151211322, 841.513934757, 761.080285426, 679.842299602, 597.791933919, 514.92106458}
```


Executar é um só comando em cada editor:

| Editores | Como executar |
|---|---|
| VS Code, VSCodium, Cursor | **Run script** acima da primeira linha (o ícone de reprodução), **Ctrl+Enter** (**Cmd+Enter** em macOS), **F5**, ou a paleta de comandos |
| IDE da JetBrains, Visual Studio | O menu **Tools** e depois **Run Epher Script** |
| Neovim, Vim | `:EpherRun` |
| Emacs, Sublime Text | `C-c C-c` no Emacs; **LSP-epher: Run Script** na paleta de comandos do Sublime Text |
| Zed | A tarefa `epher: run current file`, que precisa do comando `epher` (capítulo 4) no seu PATH |
| Eclipse | Ainda sem comando de execução; as respostas ao lado das linhas funcionam na mesma |

O painel mostra a transcrição como o painel de resultados da calculadora a mostra (capítulo 2.2): linhas de preparação esbatidas, a resposta realçada, matrizes como grelhas e cada erro na linha que o causou. Escolha um resultado para saltar para a sua linha. Cada gráfico que o script desenha é desenhado no painel como uma imagem: curvas, superfícies 3D, gráficos de dados e o sistema solar. No VS Code, nos IDE da JetBrains e no Visual Studio os gráficos são desenhados dentro do painel; no Neovim, Vim, Emacs e Sublime Text cada gráfico é escrito como arquivo SVG e aberto com o visualizador de imagens do seu sistema.

F5 no VS Code é apenas outra forma de executar: o epher não tem nada para pausar nem percorrer passo a passo, por isso não há pontos de interrupção.

### 6.5 Blocos de código epher em notas markdown

Markdown é o formato de texto simples dos arquivos README, das wikis e das aplicações de notas como o Obsidian: um arquivo `.md`. Em markdown marca um bloco como código com uma *veda* (fence), três acentos graves numa linha própria antes e depois, e a palavra a seguir à primeira veda dá o nome da linguagem. Um *bloco de código epher* é uma veda cuja palavra é `epher`, e no editor recebe tudo o que um arquivo `.epher` recebe, dentro da própria nota:

````markdown
# A note on circles

The area of a circle of radius 3:

```epher
pi * 3 ^ 2
```
````


O bloco é colorido como epher, um erro fica sublinhado no seu token e `= 28.2743338823` aparece no fim da linha.

**Todos os blocos de código epher de um arquivo são um só script.** O epher lê-os por ordem desde o topo, como se a prosa lá não estivesse. Por isso um bloco posterior pode usar um nome que um bloco anterior definiu, e é assim que uma nota flui:

````markdown
```epher
radius = 5
```

The circumference is two pi times the radius:

```epher
2 * pi * radius
```
````


O primeiro bloco mostra `= 5` e o segundo `= 31.4159265359`.

**Executar uma nota.** Execute o arquivo como executa um script (secção anterior). Cada bloco corre, por ordem, e o painel de resultados lista cada resposta com a linha da nota de onde veio, por isso um erro aponta para a linha que o causou.

Os blocos de código epher funcionam assim que abre o arquivo no VS Code, VSCodium, Cursor, nos IDE da JetBrains, no Visual Studio, no Neovim e no Eclipse. No Vim, Sublime Text e Emacs liga primeiro o markdown (uma linha; a página IDE mostra-a). O Zed não consegue anexar a linguagem a arquivos markdown, por isso lá os blocos continuam a ser blocos de código comuns.

**Obsidian.** A aplicação de notas Obsidian tem o seu próprio plugin do epher, e não precisa de comando de execução nenhum. Na vista de leitura, cada bloco de código epher mostra os seus valores ao lado das suas instruções e desenha os seus gráficos sob a linha que os produziu, e um erro aponta para a sua linha. Funciona também em telemóveis e tablets, porque o motor está dentro do plugin. Instale-o a partir dos plugins da comunidade do Obsidian: procure por epher.

### 6.6 O que o editor não faz

- **Não vê o seu trabalho guardado.** Cada arquivo, e cada nota, começa com uma folha limpa: as funções, constantes e scripts que guardou na calculadora (capítulos 3 a 5) não estão disponíveis no editor. E nada vai no outro sentido: `save`, `save script`, `language` e `theme` escritos num arquivo são ignorados sem mensagem, e uma execução não é adicionada ao histórico da calculadora. Tudo o que um script precisa, deve defini-lo ele próprio; depois corre da mesma forma no editor, na calculadora e a partir da linha de comandos.
- **Não percorre um script passo a passo.** Não há pontos de interrupção, porque não há nada para pausar.
- **Uma nota corre inteira.** Não há forma de executar um único bloco de código, e `epher note.md` não executa os blocos a partir da linha de comandos.
- **O Zed não tem funcionalidades de markdown.** Os blocos de código epher de uma nota são blocos de código comuns lá, e executar um arquivo `.epher` usa o comando `epher`, de que a tarefa de execução do Zed precisa no seu PATH.

## 7. Os seus dados e a privacidade

- O **programa epher instalado** (aplicação de ambiente de trabalho, CLI e
  TUI) guarda as funções, os scripts, o histórico e a escolha de idioma
  localmente em `~/.epher` (ou `EPHER_STORE_DIR`). Nada sai do seu
  computador.
- A **aplicação web** não guarda nada em disco: o histórico dura apenas
  enquanto a página estiver aberta. A aplicação web pode funcionar offline
  porque a própria página é guardada pelo seu navegador.
- A **extensão do editor e o plugin do Obsidian** calculam no seu
  dispositivo e não enviam nada. Os IDE da JetBrains, o Sublime Text e o Zed
  transferem o servidor de linguagem das versões do epher no GitHub uma vez, à
  primeira vez que abre um arquivo epher; depois tudo é local. Os outros
  trazem o motor dentro da extensão, ou usam o servidor que instalou.

As seis versões executam o cálculo inteiramente no seu dispositivo. Nada
é enviado para lado nenhum.

