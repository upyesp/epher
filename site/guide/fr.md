# Guide de l'utilisateur de epher

Bienvenue ! epher est une calculatrice programmable et scriptable. Le langage
qu'elle exécute s'appelle aussi epher, et c'est le même partout : dans la
calculatrice, en ligne de commande, dans votre éditeur de code et au sein d'une
note markdown. Vous pouvez l'utiliser pour un calcul rapide, ou construire vos
propres fonctions et petits programmes. Tout est disponible en huit langues.

Ce guide s'adresse aux débutants complets. Il commence par le calcul le plus
simple possible et monte jusqu'à toute la puissance du langage. Chaque
exemple montre ce que vous tapez et ce que epher répond.

Il y a six façons d'utiliser epher. Choisissez celle qui vous convient :

| Version | Ce que c'est | Quand la choisir |
|---|---|---|
| **Ligne de commande** (CLI) | Commandes texte dans un terminal | Vous vivez dans un terminal et aimez les scripts |
| **REPL** | Une session interactive `epher` à l'invite `epher>` | Pour des allers-retours rapides sans quitter le terminal |
| **Interface de terminal** (TUI) | Un programme plein écran dans le terminal | Pour une appli terminal avec graphiques et historique |
| **Application de bureau** | Un programme classique avec sa propre fenêtre | Pour une application classique |
| **Application web** (PWA) | Tourne dans votre navigateur, installable, fonctionne hors ligne | Pour démarrer au plus vite ; sans installation |
| **Éditeur** | L'extension epher dans votre éditeur de code ou votre application de notes : le langage, en direct pendant que vous tapez | Vous écrivez des scripts sous forme de fichiers, ou gardez des calculs dans des notes markdown |

L'application de bureau, la ligne de commande, le REPL et l'interface de
terminal sont un seul programme : un unique téléchargement installe la
commande `epher`, qui fait les quatre. L'application web est l'exception :
aucun téléchargement n'est nécessaire. L'éditeur est l'autre exception :
l'extension epher apporte sa propre copie du langage, donc vous n'avez pas
besoin d'installer la calculatrice.

Les six versions comprennent exactement le même langage. Apprenez-le une
fois, utilisez-le partout.

## 1. Le langage de epher

Ce chapitre enseigne le langage commun à toutes les versions de epher. Dans
l'application web ou de bureau, tapez une expression et appuyez sur
**Entrée** (ou cliquez sur le bouton **=**). Dans la CLI, lancez la session
avec `epher repl` et tapez après l'invite `epher>`. Dans la TUI
(`epher tui`), tapez et appuyez sur **Entrée**. Dans la CLI
vous pouvez aussi écrire `epher "expression"` pour évaluer directement une
expression. Dans un éditeur, tapez-le dans un fichier `.epher` et la réponse
apparaît à côté de la ligne (chapitre 6).

### 1.1 Votre premier calcul

Tapez ceci :

```epher
2 + 3 * 4
```

epher répond :

```text
14
```

La multiplication se fait avant l'addition, exactement comme en
mathématiques. Cette règle s'appelle la *précédence des opérateurs*.

### 1.2 Ordre des opérations

L'ordre complet de précédence, du plus fort au plus faible :

1. `!` factorielle et `%` pourcentage (tous deux postfixes)
2. `^` puissance
3. `*` et `/` multiplication et division
4. `+` et `-` addition et soustraction

Utilisez des parenthèses pour changer l'ordre :

```epher
(2 + 3) * 4
```

```text
20
```

L'opérateur `^` calcule les puissances et fonctionne de droite à gauche :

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

(`2 ^ 3 ^ 2` signifie `2 ^ (3 ^ 2)`, c'est-à-dire `2 ^ 9` = 512.)

Les puissances peuvent être fractionnaires. `2 ^ 0.5` est la racine carrée
de 2 :

```epher
2 ^ 0.5
```

```text
1.41421356237
```

La soustraction et la division fonctionnent de gauche à droite :

```epher
10 - 3 - 2
```

```text
5
```

Le signe `%` est un opérateur postfixé qui signifie « divisé par 100 » : `5%` vaut 0.05. Il ne regarde jamais les opérateurs autour de lui, donc `200 + 10%` vaut 200.1. Pour augmenter 200 de 10%, écrivez la multiplication :

```epher
200 * (1 + 10%)
```

```text
220
```


### 1.3 Les nombres spéciaux pi, e, tau et phi

Les constantes célèbres sont intégrées :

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

Deux autres : `tau` est un tour complet (2 pi) et `phi` est le nombre d'or :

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

### 1.4 Comparer et logique

Vous pouvez comparer des nombres. Le résultat est `true` (vrai) ou `false`
(faux) :

| Comparaison | Signification |
|---|---|
| `a > b` | a est plus grand que b |
| `a < b` | a est plus petit que b |
| `a >= b` | a est plus grand ou égal à b |
| `a <= b` | a est plus petit ou égal à b |
| `a == b` | a est égal à b (notez le double `=`) |
| `a != b` | a n'est pas égal à b |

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

Combinez les comparaisons avec `and`, `or` et `not` :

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

Donnez un nom à une valeur avec un seul `=` :

```epher
x = 5
```

```text
5
```

epher vous répète la valeur. Désormais, `x` peut être utilisé partout :

```epher
x ^ 2
```

```text
25
```

Vous pouvez changer une variable quand vous voulez. Elle garde sa valeur
jusqu'à ce que vous la changiez :

```epher
x = x + 1
```

```text
6
```

> Les noms peuvent contenir des lettres et des tirets bas, comme `radius` ou
> `my_total`. Ils ne peuvent pas contenir d'espaces ni commencer par un
> chiffre.

Trois noms sont réservés : `i`, `j` et `k`, l'unité imaginaire et les deux unités quaternioniques (sections 1.18 et 1.30).

La variable spéciale `ans` contient toujours la réponse précédente,
comme la touche `Ans` d'une calculatrice de poche, pratique pour
enchaîner les calculs :

```epher
2 + 3
ans * 2
```

```text
5
10
```

Une liste peut remplir plusieurs noms d'un coup, `{a, b} = list` prend
une liste à part, de gauche à droite (la section 1.11 montre des
fonctions qui rendent ainsi plus d'une réponse) :

```epher
{a, b} = {10, 20}; a + b
```

```text
{10, 20}
30
```

Une position que vous ne voulez pas s'écrit `_` :

```epher
{x, _} = {7, 8}; x
```

```text
{7, 8}
7
```

### 1.6 Les constantes : des noms qui ne changent jamais

Une *constante* est un nom dont la valeur ne change jamais, comme le `pi`
intégré, mais choisi par vous. Définissez-en une avec `const` :

```epher
const tax = 0.2
```
Définir une constante n'affiche rien : une constante est un réglage, comme un `def`, pas une réponse ; la liaison est bien réelle.

Utilisez-la partout où un nombre peut aller :

```epher
100 * (1 + tax)
```

```text
120
```

La valeur est figée : la changer avec `=` est une erreur,

```epher
tax = 0.25
```

```text
error: cannot assign to constant tax
```

et la redéfinir avec une valeur différente aussi :

```epher
const tax = 0.25
```

```text
error: constant already defined: tax
```

Les constantes diffèrent des variables sur un autre point : comme `pi`,
elles fonctionnent à l'intérieur de vos propres fonctions.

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

Enregistrez une constante pour les sessions futures avec `save tax`,
exactement comme une fonction (chapitre 4.4).

> Une variable et une constante ne peuvent pas porter le même nom : après
> `const tax = 0.2`, `tax = ...` est toujours une erreur. Choisissez un
> autre nom ou démarrez une nouvelle session.

### 1.7 Chaînes et print

Une chaîne est du texte entre guillemets doubles : `"hello"`. Les chaînes se concatènent avec `+`, se comparent avec `==` et `!=`, s'ordonnent avec `<` et `>` (ordre du dictionnaire), se comptent avec `len` et s'indexent à partir de 1 comme les listes :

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

Une barre oblique inverse dans une chaîne commence une **séquence
d'échappement** : `\n` est une nouvelle ligne, `\t` une tabulation, et
`\\` et `\"` sont la barre oblique inverse et le guillemet eux-mêmes,
une chaîne peut ainsi contenir un guillemet double :

```epher
s = "say \"hi\""
len("a\nb")
```

```text
say "hi"
3
```

**str(x)** écrit une valeur comme le ferait le panneau de réponse, et
**print(a, b, …)** joint ses arguments par des espaces en une ligne :

```epher
print("x =", 42)
```

```text
x = 42
```

Une petite bibliothèque couvre le reste de la rédaction de rapports.
**upper** et **lower** changent la casse, **trim** supprime les espaces
aux extrémités, **substr** prend un morceau (à partir de 1, comme tout
indice), **find** signale où un texte apparaît (0 quand il est absent),
**replace** remplace chaque copie d'un texte par une autre, **split**
casse un texte en une liste à un séparateur, **join** colle une liste
en un seul texte, et **fixed** écrit un nombre avec exactement autant
de décimales que vous le demandez, le zéro qu'un rapport veut,
conservé :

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

### 1.8 Les décisions avec if

`if` choisit entre deux valeurs :

```epher
if 3 > 2 then 10 else 20
```

```text
10
```

La forme est toujours `if condition then valeur_si_vrai
else valeur_si_faux`. La partie `else` est obligatoire.

Un exemple plus utile avec une variable :

```epher
price = 100
if price > 50 then 2 else 1
```

```text
100
2
```

> Un `if` sait aussi comparer des chaînes (section 1.7) : les deux branches
> doivent simplement être des valeurs de même nature : des nombres avec des
> nombres, des chaînes avec des chaînes.

### 1.9 Les boucles avec while

`while` répète une instruction tant qu'une condition est vraie :

```epher
x = 0; while x < 5 do x = x + 1; x
```

```text
0
5
```

Lisez ce script ainsi : *commence x à 0 ; tant que x est inférieur à 5,
ajoute 1 à x ; puis affiche x.* Le résultat est 5 parce que la boucle s'est
exécutée cinq fois.

> **Filet de sécurité :** epher arrête toute boucle après 100 000 étapes et
> affiche `error: step limit exceeded`. Cela vous protège des boucles qui ne
> se termineraient jamais. Si vous le voyez, votre condition ne devenait
> probablement jamais fausse.

Une boucle peut aussi être quittée volontairement : la section suivante
ajoute `break` et `continue`, et une fonction ajoute `return`
(section 1.11).

### 1.10 Les boucles avec for

`for` répète une instruction une fois par valeur et rassemble les valeurs du corps dans une liste : sur un intervalle `start to end` (inclus) avec un `step` facultatif, ou sur les éléments d'une liste :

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

La variable de boucle est limitée à la boucle : ensuite, le nom retrouve sa signification d'avant, tandis que les affectations d'autres noms dans le corps persistent. Avec print, une boucle écrit des lignes lisibles :

```epher
for k in 1 to 3 do print("line", k)
```

```text
{line 1, line 2, line 3}
```

Le même filet de sécurité de 100 000 étapes borne une boucle for comme un while.

**Quitter une boucle avant la fin.** `break` arrête la boucle sur
place ; les valeurs recueillies jusque-là sont la réponse de la
boucle. `continue` saute le reste du passage et passe à la valeur
suivante. Ce sont deux instructions, donc elles se placent derrière un
`if` :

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

Lisez celle du milieu ainsi : pour k de 1 à 10, si k vaut 4, stop ;
sinon, rendre k. La réponse de la boucle est les valeurs qu'elle a
vues avant de s'arrêter. La dernière paire montre `continue` qui
compte : la liste recueillie de la ligne for est le total courant -
1, puis 4, puis 9 - et les passages pairs ont été sautés, ils n'ont
donc rien ajouté. Le `total` final, 9, est la somme des valeurs
impaires. Un `if` sans `else` n'ajoute rien quand sa condition est
fausse : c'est ainsi que la première boucle ne garde que les valeurs
impaires, et qu'une boucle peut *filtrer* une liste aussi bien que la
transformer.


### 1.11 Vos propres fonctions avec def

Une fonction est un calcul avec un nom et des paramètres :

```epher
def f(x) = x ^ 2
```

Puis utilisez-la :

```epher
f(7)
```

```text
49
```

Les fonctions peuvent avoir plusieurs paramètres :

```epher
def area(w, h) = w * h
area(3, 4)
```

```text
12
```

Vous pouvez aussi définir une fonction sans paramètre :

```epher
def answer() = 42
answer()
```

```text
42
```

**Un corps de plusieurs étapes.** Quand une expression ne suffit pas,
donnez à la fonction un corps `do … end`. Les instructions
s'exécutent l'une après l'autre dans l'ordre, et la valeur de la
dernière est la réponse :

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

Le nom intermédiaire `c` vit à l'intérieur de l'appel ; il n'est pas
visible de l'extérieur, et deux appels ne voient pas le `c` l'un de
l'autre.

**return : réponse tout de suite.** `return value` répond
immédiatement et saute le reste du corps, la forme naturelle pour un
choix avec une sortie anticipée :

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

`return` fait aussi sortir d'une boucle qui cherche, au moment où
elle trouve :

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

Une règle garde les blocs lisibles : le `end` ferme toujours le do de
la fonction, un `if`, un `for` ou un `while` ne prend pas de `end`.
Un corps qui se termine sans réponse (disons, que tous les chemins
n'ont rien rendu) est une erreur, pas un silence : epher le dit et
nomme la fonction.

> **Plus d'une réponse ?** Rendez une liste, et nommez-la d'un seul
> mouvement avec la déstructuration de la section 1.5 :
> `{mean, sd} = {4, 1.6}`.

### 1.12 La récursivité : une fonction qui s'appelle elle-même

L'exemple le plus célèbre est les nombres de Fibonacci :

```epher
def fib(n) = if n <= 1 then n else fib(n - 1) + fib(n - 2)
```

```epher
fib(10)
```

```text
55
```

`fib(10)` est le dixième nombre de Fibonacci. La fonction s'appelle
elle-même avec des arguments plus petits jusqu'à atteindre `n <= 1`. Cela
fonctionne parce que la forme `if ... then ... else ...` ne calcule que la
branche dont elle a besoin.

> Le corps d'une fonction est une expression après le `=`, ou un bloc
> `do … end` de plusieurs instructions avec `return` pour les sorties
> anticipées (section 1.11). Combinez plutôt plusieurs calculs dans un
> script (section suivante) quand aucune fonction n'est nécessaire.

### 1.13 Les scripts : plusieurs instructions à la fois

Un *script* est plusieurs instructions reliées par `;` ou par des
retours à la ligne, qui signifient exactement la même chose, exécutées
l'une après l'autre :

```epher
x = 10; y = x + 5; x + y
```

```text
10
15
25
```

Les scripts sont la façon de construire de petits programmes : préparez des
variables, faites des boucles, et affichez un résultat final.

Un script est aussi **autonome** : les constantes et les fonctions qu'il
définit lui appartiennent, et elles sont oubliées quand le script se
termine ; ses variables et `ans` restent. C'est ce qui permet d'enchaîner
les exemples : un script qui commence par `const tax = 0.25` s'exécute de
la même façon à la dixième fois qu'à la première, quoi qu'aient défini
les scripts précédents. Si vous voulez qu'une constante ou une fonction
d'un script reste dans la session, terminez par `share` :

```epher
const tax = 0.2
total = 100 * (1 + tax)
share tax        # the session keeps tax; total stays with the script
```

Les retours à la ligne et `;` sont le même séparateur, et vous pouvez les
mélanger librement. Le bouton **Copier** au-dessus d'un exemple de
plusieurs lignes copie tout le script, et vous pouvez le coller directement
dans epher : le champ de saisie de l'application web et de l'application de
bureau, l'interface de terminal et `epher repl` exécutent toutes les lignes
dans l'ordre, exactement comme si vous les aviez tapées une à une. Relier
plusieurs instructions avec `;` sur une seule ligne fonctionne aussi partout,
y compris sur la ligne de commande à usage unique (section 4.1).

Un script peut aussi vivre dans un fichier du type `.epher` : l'extension
d'éditeur l'exécute en direct, chaque réponse à côté de sa ligne (chapitre 6),
et la ligne de commande l'exécute par son nom (section 4.2).


Les scripts peuvent porter des **commentaires** - des notes pour vous qu'epher ignore, à la manière de PHP. `//` ou `#` commente jusqu'à la fin de la ligne, et `/* ... */` met un bloc en commentaire. Une note sur une instruction se place à sa fin, après `//`, jamais à l'intérieur de l'instruction :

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
### 1.14 Résultats exacts : frac, dec et big

Normalement epher calcule avec des nombres décimaux comme une
calculatrice de poche, et les résultats arrondissent à douze chiffres
significatifs comme le fait une calculatrice : `0.1 + 0.2` donne
`0.3`, jamais `0.30000000000000004`. Les fractions exactes sont
activées par défaut, un résultat ayant une bonne fraction à petit
dénominateur dont le développement décimal se répète s'affiche comme
tel. `1 / 3` s'affiche `1/3` sans le demander :

```epher
1 / 3
```

```text
1/3
```

Avec **fractions exactes désactivées** dans les paramètres des
résultats (chapitre 2.2), la même division affiche
`0.333333333333`. **frac(n, d)** crée une fraction exacte qui reste
exacte à travers les calculs :

```epher
frac(1, 3)
```

```text
1/3
```

Les fractions restent exactes à travers les calculs :

```epher
frac(1, 3) * 3
```

```text
1
```

**dec(x)** crée un nombre décimal exact. `0.1 + 0.2` affiche `0.3`
dans les deux cas, la différence est arithmétique :

```epher
0.1 * 3 - 0.3
dec(0.1) * 3 - dec(0.3)
```

```text
0.0000000000000000555111512313
0.0
```

Le résultat flottant porte la petite erreur d'arrondi que tout
ordinateur fait avec les nombres décimaux ; `dec()` garde le calcul
exact.

**big(x)** crée un nombre entier exact, pour les valeurs trop grandes pour
une calculatrice de poche :

```epher
big(10 ^ 20)
```

```text
100000000000000000000
```

**Les bases** écrivent les entiers comme le fait la communauté
mathématique : `0b` pour le binaire, `0o` pour l'octal, `0x` pour
l'hexadécimal (le préfixe change l'orthographe, jamais la valeur) :

```epher
0b1010 + 0xFF
```

```text
265
```

La conversion inverse se fait avec **bin(x)**, **oct(x)** et **hex(x)** :
il donne l'orthographe préfixée d'un nombre entier, prête à être réutilisée.

```epher
hex(255)
bin(10)
```

```text
0xff
0b1010
```

**exact(x)** reconstruit la fraction exacte derrière un résultat décimal : toute valeur ayant une bonne fraction à petit dénominateur s'affiche ainsi. C'est la même reconstruction que les applications utilisent par défaut, donc `1 / 3` s'affiche généralement directement `1/3` :

```epher
exact(0.3333333333333333)
exact(0.30000000000000004)
```

```text
1/3
3/10
```

Une valeur irrationnelle comme `pi` n'a pas de bonne fraction, `exact()` la laisse donc telle quelle.

Les verbes d'affichage écrivent un nombre dans une autre notation. **scientific(x)** utilise un chiffre avant l'exposant, **engineering(x)** des exposants par pas de trois (la mantisse reste entre 1 et 1000), et **grouped(x)** insère des espaces fines comme séparateurs de milliers :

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

L'application web et le TUI proposent aussi ces choix dans les paramètres (voir chapitres 2.2 et 5.2) : fractions exactes activées/désactivées, notation Auto/scientifique/ingénieur et séparateurs de milliers. Ces paramètres ne changent que l'affichage ; les valeurs restent des nombres décimaux ordinaires.

### 1.15 Fonctions intégrées

epher possède les fonctions d'une calculatrice scientifique, regroupées par
famille.

La trigonométrie travaille en radians. Utilisez `deg` et `rad` pour
convertir :

| Fonction | Signification | Exemple | Résultat |
|---|---|---|---|
| `sin(x)`, `cos(x)`, `tan(x)` | fonctions trigonométriques | `sin(pi / 2)` | `1` |
| `asin(x)`, `acos(x)`, `atan(x)` | trigonométrie inverse | `atan(1)` | `0.7853981633974483` |
| `atan2(y, x)` | angle du point (x, y) | `atan2(1, 1)` | `0.7853981633974483` |
| `deg(x)` | radians → degrés | `deg(pi)` | `180` |
| `rad(x)` | degrés → radians | `rad(180)` | `3.14159265359` |
| `sinh(x)`, `cosh(x)`, `tanh(x)` | fonctions hyperboliques | `sinh(1)` | `1.1752011936438014` |
| `asinh(x)`, `acosh(x)`, `atanh(x)` | hyperboliques inverses | `acosh(1)` | `0` |

Puissances, racines et logarithmes (sur une calculatrice `log` est en
base 10) :

| Fonction | Signification | Exemple | Résultat |
|---|---|---|---|
| `sqrt(x)` | racine carrée | `sqrt(16)` | `4` |
| `cbrt(x)` | racine cubique | `cbrt(-27)` | `-3` |
| `root(n, x)` | racine n-ième | `root(3, 8)` | `2` |
| `exp(x)` | e puissance x | `exp(1)` | `2.71828182846` |
| `ln(x)` | logarithme népérien | `ln(e)` | `1` |
| `log(x)` | logarithme base 10 | `log(100)` | `2` |
| `log2(x)` | logarithme base 2 | `log2(8)` | `3` |
| `logb(b, x)` | logarithme en base b | `logb(2, 8)` | `3` |
| `hypot(a, b)` | hypoténuse | `hypot(3, 4)` | `5` |
| `5!` (aussi `fact(n)`) | factorielle | `5!` | `120` |

Arrondis, signes et nombres entiers :

| Fonction | Signification | Exemple | Résultat |
|---|---|---|---|
| `abs(x)` | valeur absolue | `abs(-3)` | `3` |
| `floor(x)` / `ceil(x)` | arrondir en bas / en haut | `floor(2.7)` | `2` |
| `round(x)` | le plus proche, les demis s'éloignent de zéro | `round(2.5)` | `3` |
| `trunc(x)` | supprimer la partie décimale | `trunc(-2.9)` | `-2` |
| `sign(x)` | -1, 0 ou 1 | `sign(-5)` | `-1` |
| `ncr(n, r)` | combinaisons | `ncr(52, 5)` | `2598960` |
| `npr(n, r)` | permutations | `npr(5, 2)` | `20` |
| `gcd(a, b)` / `lcm(a, b)` | diviseurs et multiples communs | `gcd(12, 18)` | `6` |
| `mod(a, b)` | reste | `mod(7, 3)` | `1` |

Les nombres premiers et les diviseurs travaillent sur des entiers :

| Fonction | Signification | Exemple | Résultat |
|---|---|---|---|
| `isprime(n)` | vrai quand n est premier | `isprime(97)` | `true` |
| `nextprime(n)` / `prevprime(n)` | les premiers les plus proches | `nextprime(10)` | `11` |
| `factors(n)` | décomposition en facteurs premiers | `factors(360)` | `2^3 * 3^2 * 5` |
| `totient(n)` | indicatrice d'Euler | `totient(12)` | `4` |
| `ndivisors(n)` | nombre de diviseurs | `ndivisors(360)` | `24` |
| `modpow(b, e, m)` | b puissance e, modulo m, exact | `modpow(2, 10, 1000)` | `24` |


Les statistiques acceptent un nombre quelconque d'arguments :

| Fonction | Signification | Exemple | Résultat |
|---|---|---|---|
| `sum(...)` / `product(...)` | totaux | `sum(1, 2, 3)` | `6` |
| `mean(...)` | moyenne | `mean(1, 2, 3)` | `2` |
| `median(...)` | valeur centrale | `median(1, 2, 3, 4)` | `2.5` |
| `min(...)` / `max(...)` | le plus petit / le plus grand | `max(4, 1, 3)` | `4` |
| `variance(...)` / `stdev(...)` | dispersion des valeurs | `stdev(2, 4)` | `1` |

Les couches exactes de la section 1.14 restent :

| Fonction | Signification | Exemple | Résultat |
|---|---|---|---|
| `frac(n, d)` | fraction exacte | `frac(1, 3)` | `1/3` |
| `dec(x)` | décimal exact | `dec(0.1)` | `0.1` |
| `big(x)` | nombre entier exact | `big(10 ^ 20)` | `100000000000000000000` |
| Binaire, octal, hexa | `0b…`, `0o…`, `0x…` | `0xFF + 0b1` |
| Orthographe en base | `bin(x)`, `oct(x)`, `hex(x)` | `hex(255)` |
| Premiers | `isprime(n)`, `factors(n)`, … | `factors(360)` |
| `bin(x)` / `oct(x)` / `hex(x)` | orthographe préfixée en base 2 / 8 / 16 | `hex(255)` | `0xff` |

Elles se combinent comme tout le reste :

```epher
min(sqrt(16), 5)
```

```text
4
```

Les constantes physiques utilisent les unités SI, comme celles d'astronomie de la section 1.29 :

| Nom | Signification | Valeur |
|---|---|---|
| `G` | constante gravitationnelle de Newton | 6.6743e-11 |
| `gamma` | constante d'Euler-Mascheroni | 0.577215664902 |
| `q_e` | charge élémentaire | 1.602176634e-19 |
| `ev` | électronvolt, en joules | 1.602176634e-19 |
| `eps_0` | permitivité du vide | 8.8541878128e-12 |
| `mu_0` | perméabilité du vide | 1.25663706212e-6 |
| `z_0` | impédance du vide | 376.730313668 |
| `m_e` | masse de l'électron | 9.1093837139e-31 |
| `m_p` | masse du proton | 1.67262192595e-27 |
| `m_n` | masse du neutron | 1.67492750056e-27 |
| `m_u` | unité de masse atomique | 1.66053906892e-27 |
| `a_0` | rayon de Bohr | 5.29177210544e-11 |
| `alpha` | constante de structure fine | 0.0072973525643 |
| `r_inf` | constante de Rydberg | 10973731.568160 |
| `mu_b` | magnéton de Bohr | 9.2740100783e-24 |
| `n_a` | constante d'Avogadro | 6.02214076e23 |
| `faraday` | constante de Faraday, C/mol | 96485.33212 |
| `r_gas` | constante molaire des gaz | 8.31446261815 |
| `atm` | atmosphère standard, en pascals | 101325 |
| `wien` | constante de longueur d'onde de Wien | 0.002897771955 |
| `phi_0` | quantum de flux magnétique | 2.067833848e-15 |
| `m_P` | Planck-Masse | 2.176434e-8 |
| `l_P` | Planck-Länge | 1.616255e-35 |
| `t_P` | Planck-Zeit | 5.391247e-44 |
| `r_e` | klassischer Elektronenradius | 2.8179403205e-15 |
| `lambda_c` | Compton-Wellenlänge | 2.42631023867e-12 |
| `mu_n` | Kernmagneton | 5.050783699e-27 |


### 1.16 Lire les erreurs

Quand quelque chose ne va pas, epher vous le dit au lieu de deviner :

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

Le dernier exemple est important : epher vous dit exactement quel nom il ne
connaît pas, pour que vous puissiez corriger votre expression.

### 1.17 Référence rapide

| Quoi | Syntaxe | Exemple |
|---|---|---|
| Addition, soustraction, multiplication, division | `+ - * /` | `7 / 2` |
| Puissance | `^` (de droite à gauche) | `2 ^ 10` |
| Factorielle | `!` (postfixe) | `5!` |
| Pourcentage | `%` (postfixe) | `200 * (1 + 10%)` |
| Parenthèses | `( )` | `(2 + 3) * 4` |
| Constantes | `pi`, `e`, `tau`, `phi` | `2 * pi` |
| Notation scientifique | `2.5e-3` | `6.02e23` |
| Comparer | `> < >= <= == !=` | `3 >= 2` |
| Logique | `and or not` | `a > 1 and a < 10` |
| Variable | `name = value` | `x = 5` |
| Constante | `const name = value` | `const tax = 0.2` |
| Décision | `if c then a else b` | `if x > 0 then 1 else -1` |
| Choisir des instructions | `if c then instruction [else instruction]` | `if k == 4 then break` |
| Boucle | `while c do statement` | `while x < 5 do x = x + 1` |
| Boucle for | `for k in a to b step s do instruction` | `for k in 1 to 5 do k^2` |
| Quitter / sauter une boucle | `break`, `continue` | `if k == 4 then break` |
| Fonction | `def name(params) = expr` ou `do … end` | `def f(x) = x ^ 2` |
| Réponse immédiate | `return value` | `if ok then return x` |
| Plusieurs noms | `{a, b} = list` (`_` saute) | `{m, sd} = stats(d)` |
| Chaînes | `"..."`, `+` joint, `s[k]`, `==`, `<` | `"a" + "b"` |
| Bibliothèque de chaînes | `upper` `lower` `trim` `substr` `split` `join` `find` `replace` `fixed` | `split("a,b", ",")` |
| Print | `print(a, b, ...)` | `print("x =", 42)` |
| Script | instructions reliées par `;` ou des retours à la ligne | `x = 1; x + 1` |
| Fraction exacte | `frac(n, d)` | `frac(1, 3)` |
| Décimal exact | `dec(x)` | `dec(0.1) + dec(0.2)` |
| Nombre entier exact | `big(x)` | `big(10 ^ 20)` |
| Reconstruire une fraction | `exact(x)` | `exact(0.3333333333333333)` |
| Scientifique, ingénieur, groupé | `scientific(x)` `engineering(x)` `grouped(x)` | `engineering(12345)` |
| Unité imaginaire | `i`, ou un littéral `4i` | `sqrt(-1)` |
| Parties d'un complexe | `re(z)` `im(z)` `arg(z)` `conj(z)` `abs(z)` | `re(3 + 4i)` |
| Résoudre une équation | `solve lhs == rhs` | `solve x^2 == 9` |
| Dérivée numérique | `derivative(expr, x)` | `derivative(x^2, 3)` |
| Intégrale définie | `integral(expr, a, b)` | `integral(x^2, 0, 3)` |
| Binaire, octal, hexa | `0b…`, `0o…`, `0x…` | `0xFF + 0b1` |
| Orthographe en base | `bin(x)`, `oct(x)`, `hex(x)` | `hex(255)` |
| Premiers | `isprime(n)`, `factors(n)`, … | `factors(360)` |
| Littéral de liste | `{…}` | `{1, 2, 3}` |
| Élément de liste | `list[k]` (à partir de 1) | `{5, 6}[2]` |
| Statistiques de liste | `mean(liste)`, `median(liste)`, … | `stdev(d)` |
| Forme de liste | `len(s)`, `sort(s)`, `mode(s)`, `range(s)`, `quartile(s, k)` | `quartile(d, 1)` |
| Régression linéaire | `linreg(xs, ys)` | `linreg(x, y)` |
| Famille de régression | `quadreg` `expreg` `powreg` `logreg` | `quadreg(xs, ys)` |
| Famille normale | `normpdf` `normcdf` `invnorm` | `invnorm(0.975)` |
| Famille t | `tpdf` `tcdf` `invt` | `invt(0.975, 10)` |
| Famille khi-deux | `chi2pdf` `chi2cdf` `invchi2` | `chi2cdf(3.84, 1)` |
| Familles discrètes | `binompdf` `binomcdf` `poissonpdf` `poissoncdf` | `binomcdf(2, 10, 0.5)` |
| Tests et intervalles | `ztest` `ttest` `zinterval` `tinterval` `chisq_gof` | `tinterval(d, 0.95)` |
| ANOVA et t apparié | `anova(listes...)`, `ttestpaired(a, b)` | `anova(g1, g2, g3)` |
| Graphiques de données | `graph scatter(xs, ys)` `histogram(data)` `boxplot(data)` | `graph boxplot(d)` |
| Nombres aléatoires | `random()`, `random(a, b)`, `randint(a, b)`, `randseed(n)` | `randint(1, 6)` |
| Tirages normaux | `randn(mu, sigma)` | `randn(0, 1)` |
| Explorateur de constantes | Aide → Constantes : toutes les constantes, groupées | Aide → Constantes |
| Grandeur | `5 m`, `60 mile/hr`, `1 km` | `2 m^2` |
| Convertir | `expr in unité` ou `expr -> unité` | `72 km/hr in m/s` |
| Préfixes | `k M G T m µ n p` modifient toute unité | `5 km`, `3 MPa`, `1 GHz` |
| Et, ou binaires | `a & b`, `a \| b` | `0xFF & 0x0F` |
| Ou exclusif binaire | `a xor b` | `5 xor 3` |
| Non binaire | `~a` | `~0` |
| Décalages | `a << n`, `a >> n` | `1 << 8` |
| Taille de mot | `bits(n)` pour 8, 16, 32, 64 | `bits(8)` |
| Relation implicite | `graph lhs == rhs` | `graph x^2 + y^2 == 1` |
| Littéral de matrice | `[[1, 2], [3, 4]]` | `[[1, 2], [3, 4]] * [[5, 6], [7, 8]]` |
| Fonctions matricielles | `det` `inv` `transpose` `trace` `dim` `ref` `rref` | `rref([[2, 1, 5], [1, -1, 1]])` |
| Solveur TVM | `tvm_n` `tvm_i` `tvm_pv` `tvm_pmt` `tvm_fv` | `tvm_pmt(360, 0.08/12, -100000, 0)` |
| VAN et TRI | `npv(rate, flows)` `irr(flows)` | `irr({-100, 60, 60})` |
| Amortissement | `amort(p, r, n, k)` | `amort(1000, 0.01, 12, 6)` |
| Intérêts | `simple_interest` `compound_interest` | `compound_interest(1000, 0.05, 2)` |

### 1.18 Nombres complexes

epher calcule automatiquement avec les nombres complexes. L'unité imaginaire est **i**, exactement comme `pi` :

```epher
i ^ 2
sqrt(-1)
```

```text
-1
i
```

À la différence de tout autre nom intégré, `i` ne peut pas être réutilisé : `i = 5` est refusé, si bien que l'unité imaginaire ne peut jamais être masquée - ni par une affectation, ni par une ancienne session enregistrée. `j` et `k`, les deux autres unités quaternioniques (section 1.30), suivent la même règle.

Écrivez un nombre complexe avec le suffixe `i`, sans signe de multiplication : `3 + 4i` est un littéral, `2.5i` fonctionne, ainsi que les littéraux à base (`0xFFi`). L'arithmétique habituelle s'étend : addition, soustraction, multiplication, division et puissances fonctionnent, et `i` suit la précédence normale (`i ^ 2` se lie comme toute puissance).

Les fonctions réelles s'étendent aussi. Avec un argument complexe elles calculent dans le plan complexe ; avec un argument réel hors de leur domaine réel elles renvoient le résultat complexe principal au lieu d'une erreur :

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

(`exp(i * pi)` vaut exactement `-1` ; les derniers chiffres sont le bruit de `sin(pi)` dans l'arithmétique de la machine.)

Quatre fonctions lisent les parties d'un nombre complexe, et `abs()` en est le module :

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

Les fonctions à entiers (`fact`, `gcd`, `floor`, `isprime`, ...) rejettent les arguments complexes avec une erreur de type.

### 1.19 Résoudre des équations

**solve** trouve les racines d'une équation à une variable. L'équation utilise `==` :

```epher
solve x^2 == 5*x + 6
```

```text
x = -1, x = 6
```

Les équations polynomiales (construites avec `+ - * ^` et des constantes) donnent toutes les racines, réelles et complexes :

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

La variable recherchée est `x` lorsqu'elle apparaît, sinon l'unique autre variable. Les constantes et variables liées agissent comme des paramètres :

```epher
const kk = 3
solve kk*x == 12
```

```text
x = 4
```

Toute autre équation est balayée numériquement sur -100..100 : les racines sont encadrées par changements de signe, donc `solve sin(x) == 0.5` liste chaque racine de l'intervalle. Deux limites honnêtes : une racine où la fonction ne fait que toucher zéro (comme `x^2 == 0` par le chemin numérique) peut être manquée, et une équation à plusieurs variables non liées est une erreur.

### 1.20 Analyse : dérivée et intégrale

**derivative(expr, p)** est la dérivée numérique de `expr` en `p`. Le premier argument reste une expression, et sa variable libre est celle que l'on dérive :

```epher
derivative(x^2, 3)
derivative(sin(t), 0)
```

```text
6
1
```

Comme l'argument reste une expression, la dérivée se trace : `graph derivative(x^3 - x, x)` dessine la courbe des pentes.

**integral(expr, a, b)** est l'intégrale définie de `a` à `b`, calculée par quadrature de Simpson adaptative :

```epher
integral(x^2, 0, 3)
integral(sin(x), 0, pi)
```

```text
9
2
```

`integral(x^2, 3, 0)` vaut `-9` (l'intégrale signée), et une borne supérieure traçable fonctionne : `graph integral(x^2, 0, x)`.

Les deux sont numériques ; les expressions doivent être à valeurs réelles sur l'intervalle, et une expression à plusieurs variables est une erreur.

### 1.21 Données : listes, statistiques et régression

Une liste est une colonne de nombres entre accolades : `{1, 2, 3}`.
Les éléments sont des expressions, la liste vide `{}` est admise, et
une liste se lie à un nom comme n'importe quelle valeur :

```epher
d = {12, 15, 14, 16, 13, 15, 14, 17}
d[2]
len(d)
```

`list[k]` est le k-ème élément, indexé à partir de 1 comme sur une
calculatrice ; un index hors de la liste est une erreur. Le crochet
lie plus fort que `^`, donc `d[2]^2` vaut `(d[2])^2`.

L'arithmétique sur une liste est élément par élément, un simple
nombre s'appliquant à chaque élément :

```epher
{1, 2, 3} * 2
{1, 2, 3} + 10
```

Deux listes doivent avoir la même longueur pour `+ - * / ^`. `==` et
`!=` comparent des listes entières ; les comparaisons d'ordre les
refusent.

Les fonctions statistiques prennent une liste pour seul argument (la
forme à plusieurs arguments reste, `mean(1, 2, 3)` fonctionne
toujours) : `sum product mean median mode variance stdev min max
range`. Les nouvelles fonctions de forme sont `len(liste)`, `sort(liste)`
(copie croissante), `mode(liste)` (valeur la plus fréquente, la plus
petite en cas d'égalité), `range(liste)` (plus grande moins plus petite
valeur) et `quartile(liste, k)` pour k de 1 à 3 (quartiles à la TI,
médiane des moitiés) :

```epher
mean(d)
median(d)
quartile(d, 1)
```

**linreg(xs, ys)** ajuste la droite des moindres carrés à deux listes
de même longueur et la rapporte avec le coefficient de corrélation r :

```epher
linreg({1, 2, 3, 4}, {2.1, 4.2, 5.8, 8.1})
```

La droite ajustée est un affichage, comme les racines de solve ; le
dessin de l'ajustement vit sur le nuage de points (section 1.23).

Le reste de la famille de régression ajuste les modèles vers lesquels les calculatrices grandissent : **quadreg** ajuste `y = a*x^2 + b*x + c` (au moins 3 points), **expreg** ajuste `y = a*e^(b*x)` (y > 0), **powreg** ajuste `y = a*x^b` (x et y > 0), et **logreg** ajuste `y = a + b*ln(x)` (x > 0). Chacun rapporte le modèle avec son r :

```epher
quadreg({1, 2, 3, 4}, {1, 4.1, 8.9, 16.2})
expreg({1, 2, 3}, {2.7, 7.4, 20.1})
```

```text
y = 1.05*x^2 + -0.21*x + 0.2 (r = 0.9999)
y = 0.9911*e^(1.0037*x) (r = 1)
```

Le r d'un ajuster transformé est la corrélation de la paire linéarisée : le même nombre que TI et NumWorks rapportent. Chaque modèle peut aussi se tracer sur un nuage de points : `graph scatter(xs, ys, quadreg)` (ou expreg, powreg, logreg) trace les points avec la courbe de ce modèle.

### 1.22 Distributions et tests d'hypothèse

Les fonctions de probabilité couvrent la normale centrée réduite, la
loi de Student, le khi-deux, la loi binomiale et la loi de Poisson.
La famille normale prend un ou trois arguments, un seul argument est
la normale centrée réduite :

```epher
normcdf(1.96)
invnorm(0.975)
normcdf(12, 10, 2)
```

`normpdf(x[, mu, sigma])`, `normcdf(x[, mu, sigma])`, `invnorm(p[,
mu, sigma])` ; `tpdf(x, df)`, `tcdf(x, df)`, `invt(p, df)` ;
`chi2pdf(x, df)`, `chi2cdf(x, df)`, `invchi2(p, df)` ;
`binompdf(k, n, p)`, `binomcdf(k, n, p)` ; `poissonpdf(k, lambda)`,
`poissoncdf(k, lambda)`. Les fonctions `inv*` répondent à la question
inverse : `invt(0.975, 10)` est la valeur de t sous laquelle se trouve
97.5 % de la masse.

Les tests prennent une liste de données et rapportent la statistique
et la p-value bilatérale sous forme de texte ; les intervalles
rapportent `(bas, haut)` au niveau que vous nommez :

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

`ttest(données, mu0)` et `tinterval(données, niveau)` utilisent
l'écart type d'échantillon (n−1) ; `ztest(données, mu0, sigma)` et
`zinterval(données, sigma, niveau)` ont besoin du sigma connu.
`chisq_gof(observés, attendus)` est le test d'adéquation à k−1 degrés
de liberté. Les résultats sont des textes d'affichage : lisibles et
copiables, mais l'arithmétique ne peut pas les toucher.

Deux tests de plus partagent la même forme. **anova(liste1, liste2, …)** est l'analyse de variance à un facteur sur deux groupes ou plus (des longueurs inégales conviennent) et rapporte F avec sa valeur p :

```epher
anova({1, 2, 3}, {4, 5, 6}, {7, 8, 9})
```

```text
F = 27, p = 0.001
```

**ttestpaired(a, b)** est le test t apparié : il prend les différences de deux listes de même longueur et les teste contre 0 , le test de classe « avant et après » :

```epher
ttestpaired({80, 85, 90}, {82, 84, 91})
```

```text
t = -0.7559, p = 0.5286
```

### 1.23 Graphiques de données

La famille graphique accepte aussi des listes : un nuage de points,
un histogramme et une boîte à moustaches. Un graphique de données
occupe le panneau seul, comme un système solaire, la dernière
commande gagne, et `graph clear` le vide.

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

**scatter(xs, ys)** trace les points et, à partir de deux points, la
droite des moindres carrés, légendée `y = a*x + b (r = …)`.
**histogram(données[, classes])** trace un histogramme de fréquences ;
le nombre de classes est facultatif (règle de Sturges par défaut) et
doit être un entier entre 1 et 50. **boxplot(données)** trace la boîte
à moustaches : minimum, Q1, médiane, Q3, maximum, moustaches jusqu'aux
extrêmes. La fenêtre s'ouvre ajustée aux données, les mots-clés
`from a to b` ne s'appliquent toujours pas, et une fois tracé, le
graphique se zoome exactement comme un tracé de courbes : la molette,
un pincement et le curseur de zoom fonctionnent, et l'export enregistre
ce que montre le panneau.

Un troisième mot facultatif choisit le modèle : `graph scatter(xs, ys, quadreg)` (ou expreg, powreg, logreg) trace cet ajuster au lieu de la droite.
### 1.24 Nombres aléatoires

`random()` tire un nombre uniforme dans `[0, 1)`, `random(a, b)` un dans
`[a, b)`, et `randint(a, b)` un entier de l'intervalle fermé `[a, b]`,
un lancer de dé :

```epher
randseed(7)
randint(1, 6)
```

```text
7
3
```

La séquence est reproductible : `randseed(n)` réinitialise le générateur
avec `n` et l'affiche, de sorte que la même graine rejoue les mêmes tirages
dans chaque session et chaque interface.

**randn(mu, sigma)** tire de la loi normale de moyenne mu et d'écart-type sigma (Desmos l'appelle randomNormal, TI l'appelle randNorm) :

```epher
randseed(7)
randn(0, 1)
```

```text
7
1.36499229746
```

La même graine rejoue les mêmes tirages, exactement comme les tirages uniformes.

### 1.25 Unités et conversion

Un nombre suivi d'une unité devient une *grandeur* : la valeur en
unités SI plus ses dimensions. Le tableau des unités couvre les unités
de base et dérivées du SI (`m`, `s`, `kg`, `A`, `K`, `mol`, `cd`,
`Hz`, `N`, `Pa`, `J`, `W`, `C`, `V`, `F`, `ohm`, `S`, `Wb`, `T`, `H`,
`lm`, `lx`, `Bq`, `Gy`, `Sv`), les unités courantes (`min`, `hr`, `d`,
`yr`, `L`, `t`, `bar`, `atm`, `torr`, `psi`, `eV`, `mile`, `yd`, `ft`,
`inch`, `nmi`, `lb`, `oz`, `gal`, `qt`, `pt`, `mph`, `knot`) et les
suffixes d'astronomie de la section 1.29. Les unités composées
s'enchaînent : `60 mile/hr` et `5 m/s^2` sont des unités simples.

```epher
60 mile/hr
```

```text
60 mile/hr
```

Les préfixes SI les modifient toutes : `k M G T m µ n p` sont kilo,
méga, giga, téra, milli, micro, nano, pico, `5 km`, `3 MPa`, `1 GHz`
fonctionnent, et `2 kg` est le kilogramme lui-même.

Les dimensions sont vérifiées : additionner ou comparer des grandeurs
d'unités différentes donne une erreur au lieu de mélanger mètres et
secondes :

```epher
5 m + 3 s
```

```text
error: dimension error: cannot add 5 m and 3 s
```

L'arithmétique compose les dimensions : `5 m * 3 m` vaut `15 m^2`,
`(3 m)^2` vaut `9 m^2`, `sqrt(4 m^2)` vaut `2 m`, et une expression
entière dont les dimensions s'annulent redevient un nombre ordinaire
(`5 m / 5 m` vaut `1`). Les résultats préfèrent le nom dérivé exact
quand les dimensions correspondent, `5 kg * 3 m / 1 s^2` répond
`15 N`.

**Conversion.** `expr in unité` (ou `expr -> unité`) affiche une
grandeur dans l'unité nommée ; les dimensions doivent correspondre.
`in` a la liaison la plus faible des opérateurs, donc `5 m + 3 m in km`
convertit toute la somme :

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

Les échelles de température (Celsius, Fahrenheit) ne sont pas des
unités ici, les kelvins le sont, et `K` fonctionne comme n'importe
quelle autre.


### 1.26 Opérations binaires

Les littéraux de base de la section 1.15 sont faits pour ça : `0b101`,
`0o17`, `0xFF`. Les opérateurs binaires travaillent sur des entiers et
répondent avec des entiers exacts :

```epher
0xFF & 0x0F
```

```text
15
```

| Opérateur | Signification |
|---|---|
| `a & b` | et binaire |
| `a \| b` | ou binaire |
| `a xor b` | ou exclusif binaire |
| `~a` | non binaire (complément à deux) |
| `a << n` | décalage à gauche (multiplier par 2^n) |
| `a >> n` | décalage à droite, arithmétique (diviser par 2^n, arrondi vers le bas) |

Les résultats sont des entiers `big` exacts, donc `1 << 60` garde
chaque chiffre. La taille de mot est de 64 bits par défaut : les
résultats se lisent en complément à deux signé, donc `~0` vaut -1 et
`1 << 100` enveloppe à 0. `bits(n)` change la taille de mot à 8, 16,
32 ou 64, et `bits()` la rapporte :

```epher
bits(8)
~0
```

```text
8
-1
```

Un décalage négatif inverse la direction (`8 << -1` vaut `4`). Le
`and` et le `or` booléens gardent leurs sens ; `&` et `|` sont les
graphies binaires.


### 1.27 Relations implicites

Une équation à deux inconnues se trace comme une courbe : la famille graphique échantillonne la relation par marching squares et dessine son contour zéro. Le cercle, la parabole et la droite verticale, chacun une seule commande :

```epher
graph x^2 + y^2 == 1
```

```epher
graph y == x^2
```

```epher
graph x == 2
```

La relation est échantillonnée sur le carré de `from a to b` (ou la fenêtre par défaut), donc `graph x^2 + y^2 == 1 from -2 to 2` cadre la fenêtre du cercle. Tout ce qu'une courbe peut faire s'applique : la légende affiche l'équation, les curseurs animent ses constantes, et l'image se zoome, se déplace et s'exporte comme n'importe quelle autre. Les remplissages d'inégalité (`y < …`, `y > …`) restent des courbes ombrées ; une relation n'a pas de points d'intérêt.


### 1.28 Matrices

Une matrice est une grille de nombres, écrite comme des rangées de
listes : `[[1, 2], [3, 4]]` est la matrice 2×2. `+` et `-` sont terme à
terme (formes égales), `*` est le produit matriciel, un nombre met à
l'échelle terme à terme, et `^` est la puissance matricielle entière
(`A ^ 0` est l'identité, donc les puissances demandent des matrices
carrées). `M[2][1]` est l'élément de la ligne 2, colonne 1, les
lignes s'indexent comme des listes, à partir de 1.

```epher
[[1, 2], [3, 4]] * [[5, 6], [7, 8]]
```

```text
[[19, 22], [43, 50]]
```

Les fonctions matricielles couvrent le minimum de la classe : `det(M)`
(carrées seulement), `inv(M)` (les singulières sont une erreur),
`transpose(M)`, `trace(M)` (carrées), `dim(M)` (la liste `{lignes,
colonnes}`), et `ref(M)` avec `rref(M)` pour la réduction. Les
systèmes linéaires se résolvent par rref sur la matrice augmentée :

```epher
rref([[2, 1, 5], [1, -1, 1]])
```

```text
[[1, 0, 2], [0, 1, 1]]
```

Les lignes se lisent `x = 2`, `y = 1`, la dernière colonne de la
matrice augmentée réduite. Les fractions exactes s'affichent dans les
matrices comme dans les listes, donc `inv([[1, 2], [3, 4]])` montre
`[[-2, 1], [3/2, -1/2]]`.


### 1.29 Astronomie et système solaire

epher parle astronomie : suffixes d'unités, constantes physiques, fonctions
de calendrier et de temps, et une éphéméride en direct pour le Soleil, la
Lune, les planètes et Pluton. Tout fonctionne hors ligne.

**Des unités qui parlent astronomie.** Écrivez un nombre suivi d'un
suffixe d'unité et epher le convertit en unités SI sur-le-champ :

| Suffixe | Unité | Convertit en |
|---|---|---|
| `AU` ou `au` | unité astronomique | mètres |
| `pc` | parsec | mètres |
| `ly` | année-lumière | mètres |
| `deg` | degré | radians |
| `arcmin`, `arcsec` | minute et seconde d'arc | radians |
| `min`, `hr`, `d`, `yr` | minute, heure, jour, année julienne | secondes |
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

Un exemple travaillé par suffixe, à copier :

| Suffixe | Essai | Résultat |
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

Les suffixes font partie de la grammaire : aucune constante utilisateur ne
peut changer ce que signifie `3.2 AU`, et `h` reste la constante de Planck ;
les heures s'écrivent `hr`. Les fonctions renvoient des comptages en
unités naturelles ; un suffixe convertit un comptage en SI, ainsi
`mag2jy(20)` est un comptage en janskys et `mag2jy(20) Jy` le même flux en
watts par mètre carré hertz.

**Constantes astronomiques.** `au`, `pc`, `ly`, `c`, `g`, `h`, `h_bar`,
`k_b`, `sigma_sb`, `m_sun`, `r_sun`, `l_sun`, `m_earth`, `r_earth`, `m_moon`, `r_moon`
fonctionnent comme `pi`, et vous pouvez les masquer par vos propres
constantes.

Un exemple par constante, à copier :

| Constante | Grandeur | Essai | Résultat |
|---|---|---|---|
| `au` | unité astronomique | `1 au in km` | `149597870.7 km` |
| `pc` | parsec | `pc / au` | `206264.806247` |
| `ly` | année-lumière | `ly / au` | `63241.0770843` |
| `c` | vitesse de la lumière (m/s) | `c / 1000` | `299792.458` (km/s) |
| `g` | gravité standard (m/s²) | `g` | `9.80665` |
| `h` | constante de Planck (J·s) | `h` | `0.000000000000000000000000000000000662607015` |
| `h_bar` | constante de Planck réduite | `h_bar` | `0.000000000000000000000000000000000105457181765` |
| `k_b` | constante de Boltzmann (J/K) | `k_b` | `0.00000000000001380649` |
| `sigma_sb` | constante de Stefan-Boltzmann | `sigma_sb * 5772 ^ 4` | `12902411456/205` (le flux de la surface du Soleil, environ 62,9 MW/m²) |
| `m_sun` | masse solaire (kg) | `m_sun / m_earth` | `332954.355179` |
| `r_sun` | rayon solaire (m) | `r_sun / r_earth` | `109.197928112` |
| `l_sun` | luminosité solaire (W) | `l_sun / (4 * pi * (1 au) ^ 2)` | `1361.16646541` (la constante solaire) |
| `m_earth` | masse terrestre (kg) | `m_earth / m_moon` | `81.342958322` |
| `r_earth` | rayon terrestre (m) | `r_earth / r_moon` | `3.66697363877` |
| `m_moon` | masse lunaire (kg) | `m_moon / m_earth` | `0.0122936271391` |
| `r_moon` | rayon lunaire (m) | `r_earth / r_moon` | `3.66697363877` |


**Dates et temps.** `jd(y, m, d [, hr])` et `mjd(...)` convertissent une
date du calendrier en date julienne, `now()` lit l'instant présent :

```epher
jd(2000, 1, 1, 12)
```

```text
2451545
```

`delta_t(jd)` est la correction TT - UT1, et `lst(jd, lon)` est le temps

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

**Relire un jour julien.** Un jour julien n'est qu'un compteur de jours : il faut le traduire avant de le lire comme une date. La conversion standard de la communauté (Meeus, « Astronomical Algorithms », chap. 7 ; la routine `jd2cal` de l'IAU SOFA) transforme un JD en **date du calendrier grégorien** et en **heure UT** ; la notation est le date-heure **ISO 8601** qu'impriment JPL Horizons et astropy. epher possède les trois formes en fonctions intégrées : `date(jd)` donne `{year, month, day}`, `time(jd)` donne l'heure sous forme `{hour, minute, second}` en UT, et `iso(jd)` écrit l'instant entier en texte `YYYY-MM-DDTHH:MM:SS` :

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

Les trois sont l'inverse exact de `jd()` : `jd()` appliqué à ce que rend `date()` redonne le JD d'origine. Le changement de calendrier du 1582-10-15 est géré : les JD à partir de `2299160.5` se lisent comme dates grégoriennes, les antérieurs comme juliennes, et `iso(0)` est l'époque elle-même, `-4712-01-01T12:00:00`. `time()` arrondit à la seconde la plus proche ; `iso()` laisse une demi-seconde basculer vers le jour suivant pour que la date-heure reste fidèle à l'instant. Les JD inférieurs à `0` sont hors du domaine du calendrier et déclenchent une erreur de domaine.
sidéral local en heures pour une longitude est en degrés.

**Heures, minutes et secondes.** `hms2deg(h, m, s)` convertit l'ascension
droite en degrés, `dms2deg(d, m, s)` un angle sexagésimal, et
`deg2hms(x)` / `deg2dms(x)` réécrivent un angle en texte :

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

**Le ciel, quantifié.** Donnez à chaque fonction d'accès un numéro de
corps : Mercure 1, Vénus 2, Mars 4, Jupiter 5, Saturne 6, Uranus 7,
Neptune 8, Pluton 9, Soleil 10, Lune 11 (la Terre est 3, l'observatrice,
jamais une cible).

| Fonction | Signification |
|---|---|
| `ra(b, jd)`, `decl(b, jd)` | ascension droite et déclinaison géocentriques (degrés) |
| `dist(b, jd)` | distance en UA |
| `alt(b, jd, lat, lon)`, `az(b, jd, lat, lon)` | hauteur et azimut topocentriques (degrés, vrais) |
| `rise(b, jd, lat, lon)`, `set(...)`, `transit(...)` | événements du jour solaire local, en dates juliennes |
| `mag(b, jd)` | magnitude apparente |
| `phase(b, jd)`, `illum(b, jd)` | angle de phase (degrés) et fraction éclairée |
| `diam(b, jd)` | diamètre angulaire (degrés) |
| `satx(5, s, jd)`, `saty(5, s, jd)`, `satz(5, s, jd)` | une lune de Jupiter (s 1-4 : Io, Europa, Ganymede, Callisto) ou de Saturne (s 1-8 : Mimas, Enceladus, Tethys, Dione, Rhea, Titan, Hyperion, Iapetus), en rayons de la planète (x ouest, y nord, z vers vous) |
| `satsep(5, s, jd)` | séparation de la lune au centre de la planète, en secondes d'arc |
| `satphen(5, s, jd)` | état de la lune : 0 visible, 1 transit, 2 occultée, 3 dans l'ombre, 4 passage d'ombre |

```epher
decl(10, jd(2000, 6, 21, 1.8))
```

```text
23.437882351
```

Les accesseurs restants à l'œuvre, un exemple chacun (les dates utilisent Greenwich, 51.4779 N, 0 E) :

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

rise, set et transit répondent en jours juliens ; `iso()` (ci-dessus) les relit :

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

Latitudes et longitudes sont en degrés, est positif. Les positions sont
géocentriques sauf observateur donné. Pluton suit une orbite approchée,
honnête à environ une minute d'arc, bien en dessous de la précision des
autres corps ; les éclipses et les recherches de conjonctions ne sont pas
incluses.

**Optique et lumière.** `kepler(M, e)` résout l'équation de Kepler,
`airmass(alt)` est la masse d'air sec(z), `dawes(d)` le pouvoir séparateur
d'une ouverture de d millimètres en secondes d'arc, et `dist_mod(mu)`
convertit un module de distance en parsecs.

`mag2jy(m)` et `jy2mag(f)` convertissent entre magnitude et densité de flux :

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

**Saisons.** `march_equinox(year)`, `june_solstice(year)`,
`september_equinox(year)` et `december_solstice(year)` renvoient la date
julienne de chaque changement de saison :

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

**Le système solaire en 3D.** La commande `solar3d` dessine tout le
système : le Soleil et les neuf planètes (de Mercure à Neptune, et
Pluton), chaque orbite en courbe, chaque planète en point, avec une
traînée qui s'efface et montre où elle était et dans quelle direction elle
se déplace. La Lune n'est pas dessinée : à cette échelle, elle se trouve
sur la Terre à un pixel près. La ligne sous le titre nomme l'instant que
vous regardez, sous forme de date et d'heure UTC avec le jour julien à
côté (`2020-07-01 00:00 UTC · JD 2459031.5`), et suit le curseur de temps
quand il bouge :

```epher
solar3d jd(2020, 7, 1)
```

Chaque panneau solaire a un curseur de temps. Si le temps est une
constante que vous pouvez régler, le curseur est cette constante :
donnez le temps sous la forme `const t = now(); solar3d t` et appuyez sur
le bouton lecture pour voir les planètes bouger. Un temps littéral tel
que `solar3d jd(2020, 7, 1)` ou `solar3d now()` reçoit son propre curseur,
étiqueté `t`, lié à l'instant dessiné : faites-le glisser ou lancer la
lecture et la scène bouge, tandis que votre expression reste dans
l'historique exactement comme vous l'avez écrite. La valeur du curseur se
lit comme la même date et le même jour julien, et sa piste reste immobile
lorsque vous faites glisser (un glissement déplace la date proportionnellement
au pointeur ; la piste ne se recentre que lorsque le panneau change : une
nouvelle expression, une case de légende, un préréglage, un changement de
balayage ou le début de la lecture). Le contrôle **Sweep** sous le curseur
de temps choisit ce que couvre un cycle de lecture : **Inner** est une
orbite de Mars, **Giants** une de Jupiter, **All** l'orbite la plus externe
à l'écran, pour que vous puissiez regarder les planètes intérieures voyager
tout en gardant tout le système en vue. Il démarre sur **All** et indique
quelle bande est active ; une nouvelle expression solaire ou **Clear graph**
le remet sur **All**.

Le Soleil est toujours affiché et n'a pas de case ; il est dessiné en
dernier, pour que les planètes ne le recouvrent jamais. Décochez une
planète dans la légende pour masquer son orbite, sa traînée et son point
(le cadre se réajuste à ce qui reste, et un balayage **All** suit), ou
utilisez les boutons **Show** à côté de la légende : **Inner** montre de
Mercure à Mars, **Giants** de Jupiter à Neptune, **All** toutes les
planètes y compris Pluton. Les points gardent leur taille à chaque zoom
(les planètes 4 pixels, le Soleil 6), si bien que zoomer ouvre les orbites
au lieu d'agrandir les planètes. Glissez ou utilisez les flèches pour
pivoter, `clear` pour vider, et `solar3d save file.svg` pour exporter ce
que le panneau montre, planètes masquées exclues, dans la TUI comme dans
les applications. La ligne sous le tracé résume la même chose : glisser
pour pivoter, molette ou pincement pour zoomer, flèches pour pivoter,
décocher une planète pour la masquer, le balayage choisit ce que couvre un
cycle de lecture, et le bouton de lecture fait tourner le curseur de temps.

L'éphéméride est calculée par le crate solar-ephemeris
(github.com/Protonmatter/sol), validé contre JPL Horizons ; merci à son
auteur. La précision est de l'ordre de la seconde d'arc pour le Soleil, la
Lune et les planètes sur environ 5000 ans autour du présent.
**Rotations : les quaternions.** Un quaternion est un nombre à quatre parties qui porte un virage. epher traite les quaternions de façon complète à la section 1.30 : l'algèbre, l'application de rotation, les matrices de rotation, slerp et les noms réservés `j` et `k`. Le volet astronomique de l'histoire, c'est l'horizon : `qeq2hor` plus bas tourne un vecteur unitaire équatorial vers le repère de l'observateur, si bien qu'une seule rotation porte une étoile de l'ascension droite et la déclinaison à la hauteur et l'azimut.

**L'horizon comme rotation.** `qeq2hor(jd, lat, lon)` donne le quaternion
qui tourne un vecteur unitaire équatorial vers le repère horizontal de
l'observateur, dont les axes sont est, nord et zénith. Une étoile est un
vecteur unitaire construit avec son `ra` et son `decl` ; tournez-le et
lisez la hauteur et l'azimut, ils coïncident avec `alt`/`az` (à la
seconde d'arc près pour une étoile ou une planète ; pour la Lune utilisez
`alt`/`az`, sa parallaxe atteint presque un degré) :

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

Les deux écarts sont de l'ordre de la seconde d'arc ; la parallaxe du
Soleil (8,8 secondes d'arc) est le terme dominant, c'est pourquoi une
étoile coïncide à l'arrondi près. Constantes et fonctions sont dans la
[reference](../../reference/#9-built-in-constants).


### 1.30 Quaternions

Un quaternion est un nombre à quatre parties, noté `w + xi + yj + zk` avec
la partie scalaire en premier. Il étend les nombres complexes (section
1.18) : là où une valeur complexe a la seule unité `i`, un quaternion en a
trois, `i`, `j` et `k`, si bien que la somme de quatre termes est un seul
littéral :

```epher
1 + 2i + 3j + 4k
```

```text
1 + 2i + 3j + 4k
```

`quaternion(w, x, y, z)` écrit la même valeur, parties dans l'ordre :

```epher
quaternion(1, 2, 3, 4)
```

```text
1 + 2i + 3j + 4k
```

Les parties ressortent avec `re`, `im`, `qw`, `qx`, `qy` et `qz` :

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

L'affichage reste court quand il peut : un quaternion sans partie
vectorielle s'imprime comme un nombre simple, et un quaternion sans partie
scalaire s'imprime sans elle.

```epher
qw(1 + 2i + 3j + 4k)
ln(qaxis({0, 0, 1}, 90 deg))
```

```text
1
0.785398163397k
```

(Le logarithme est expliqué plus bas.)

**L'algèbre.** La multiplication est celle de Hamilton : chaque unité
s'élève au carré en -1, et deux unités différentes anticommuent,
`i * j = k` tandis que `j * i = -k` :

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

Les nombres réels et les valeurs complexes participent directement ; la
réponse est un quaternion. Les quantités, les listes, les matrices et les
types numériques exacts ne deviennent pas des quaternions.

```epher
2 * (1 + 2i + 3j + 4k)
(1 + 2i) * quaternion(0, 0, 0, 1)
```

```text
2 + 4i + 6j + 8k
-2j + k
```

Une habitude à prendre : les unités se lient à leur nombre comme en
algèbre, si bien que dans `4k * q` la multiplication a lieu avant que la
chaîne de `+` soit finie. Seule la partie `4k` rencontre `q` :

```epher
1 + 2i + 3j + 4k * quaternion(2, 0, 0, 1)
(1 + 2i + 3j + 4k) * quaternion(2, 0, 0, 1)
```

```text
-3 + 2i + 3j + 8k
-2 + 7i + 4j + 9k
```

Mettez le littéral entier entre parenthèses quand vous voulez le produit
entier. C'est la même règle que Python applique à ses littéraux complexes.

Le reste de la boîte à outils : le conjugué, le module, le quaternion
unitaire, l'inverse et la division (qui multiplie par l'inverse) :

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

`q * qinv(q)` vaut 1 à l'arrondi flottant près, parce que l'inverse divise
par le module au carré. L'égalité compare partie par partie ; il n'y a pas
d'ordre sur les quaternions, et `q == 3` est une erreur de type, pas faux.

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

**Les quaternions portent des virages.** Un quaternion unitaire encode une
rotation d'un angle autour d'un axe. `qaxis(axis, angle)` construit le
virage : l'axe est une liste de 3 éléments, l'angle est en radians et
`90 deg` convertit les degrés. `qrot(q, v)` tourne le vecteur de 3
éléments `v` par `q` ; `q * {1, 0, 0}` est refusé, car la rotation passe
par son nom :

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

La minuscule première coordonnée est un arrondi flottant, pas une réponse
fausse : `cos(45 deg)` n'est pas une fraction binaire exacte.

Multiplier des quaternions compose des virages, celui de droite d'abord :
dans `qrot(p * q, v)`, `q` tourne `v`, puis `p` tourne le résultat :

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

`{1, 0, 0}` n'est pas touché par le virage autour de `x` et atterrit sur
`y` ; `{0, 0, 1}` est tourné vers `-y` par le virage en `x`, puis vers `x`
par le virage en `z`.

Toute rotation a deux noms : `q` et `-q` sont la même rotation. `qangle`
répond un angle dans `0..2pi`, si bien que les deux noms se lisent `t` et
`2pi - t` :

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

`q2m` et `m2q` font le pont vers la matrice de rotation 3x3. Le pont suit
la convention de SPICE, et `m2q` répond toujours le représentant dont la
partie scalaire n'est pas négative :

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

Un virage de 120 degrés autour de la diagonale porte `x` à `y` à `z`,
voilà pourquoi la matrice est une permutation de l'identité (à l'arrondi
près).

**Exponentielle, logarithme et puissances.** Pour un quaternion unitaire,
`exp` et `ln` sont l'application de rotation : `exp(u * a)` est le
quaternion `cos(a) + u * sin(a)`, et `ln` fait le chemin inverse et
répond l'axe `u` fois l'angle encodé. `exp(quaternion(0, 0, 0, pi / 2))`
est l'encodage d'un quart de virage, `k`, et `ln` d'un virage de 90
degrés répond l'axe fois 45 degrés :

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

`sqrt` divise le virage par deux, `^` avec un nombre entier le répète, et
`exp(ln(q))` revient exactement :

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

La racine du virage de 90 degrés est le virage de 45 degrés, et le cube du
virage de 30 degrés donne le virage de 90 degrés.

`log` reste décimal, même sur les quaternions : c'est `ln(q)` divisé par
`ln(10)`, partie par partie. Prenez `ln` pour l'application de rotation et
`log` quand vous voulez le logarithme décimal :

```epher
log(qaxis({0, 0, 1}, 90 deg))
```

```text
0.34109408846k
```

La famille trigonométrique (`sin`, `cos` et compagnie) refuse les
quaternions.

**Interpolation : qslerp.** `qslerp(q1, q2, t)` suit le plus court chemin
entre deux virages sur la sphère des quaternions unitaires : `t = 0`
répond `q1`, `t = 1` répond `q2`, et les valeurs hors de `[0, 1]`
continuent sur le même grand cercle :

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

Le premier est le virage à mi-chemin, 45 degrés autour de `z` ; le second
est le virage de 60 degrés entre 30 et 90 ; le troisième continue à 20
pour cent au-delà du bout à 90 degrés, jusqu'à 108 degrés.

Les noms `i`, `j` et `k` sont réservés et ne peuvent jamais être
réaffectés (section 1.5). Un paramètre de fonction nommé `k` reste à
vous : la réservation protège les unités, pas votre vocabulaire.

Les quaternions rendent service en astronomie : `qeq2hor` (section 1.29)
construit la rotation de l'équateur à l'horizon, si bien qu'une seule
rotation porte une étoile de l'ascension droite et la déclinaison à la
hauteur et l'azimut.

### 1.31 Finance

epher parle argent aussi bien qu'astronomie : un solveur de valeur
temps de l'argent, l'amortissement des prêts, les intérêts et
l'analyse de flux de trésorerie, tout hors ligne. Tout ce qui suit
rend des nombres simples, pas des chaînes de devise, : les
réponses sont indépendantes de la monnaie et retournent directement
dans l'arithmétique. Les taux sont toujours par période et en
fraction : `0.08/12` est un taux annuel de 8 % facturé chaque mois,
et `0.01` vaut 1 % (le suffixe `%` de 1.2 marche aussi : `6 * 100%`
vaut 0.06).

**La convention de signes.** Le solveur suit le standard des
calculatrices (TI) : l'argent que vous versez est négatif, celui que
vous recevez est positif. Pour un prêt contracté, le versement est
négatif et les mensualités positives ; pour un plan d'épargne, les
dépôts sont négatifs et le capital récolté positif. Cinq champs
cohérents annulent le solde :

```text
pv*(1+r)^n + pmt*(1+r*begin)*((1+r)^n - 1)/r + fv = 0
```

Des signes mélangés (prêt et mensualités négatifs tous les deux) se
lisent « l'argent ne s'équilibre jamais », et le solveur répond par
une erreur de domaine plutôt que par un nombre absurde.

**Les cinq champs en clair.** Les lettres viennent de la tradition
des calculatrices ; elles méritent d'être expliquées une fois. Une
période est un pas du problème : un mois pour un prêt mensuel, un an
pour un prêt annuel. Le taux s'écrit `r` dans tout ce guide, jamais
`i` - `i` est l'unité imaginaire (1.18) :

| Champ | En clair |
|---|---|
| `n` | le nombre de périodes : combien de paiements ou d'étapes de capitalisation. Un prêt de 30 ans facturé mensuellement court n = 360 périodes. |
| `r` | le taux d'intérêt par période, en fraction (0.01 vaut 1 %). Un taux annuel de 8 % facturé mensuellement donne r = 0.08/12. |
| `pv` | la valeur actuelle : ce que vaut aujourd'hui le prêt ou la somme - le montant emprunté, ou le prix payé maintenant. |
| `pmt` | la mensualité : le montant fixe qui change de main à chaque période. |
| `fv` | la valeur finale : le solde quand la dernière période est terminée. 0 pour un prêt remboursé ; l'objectif d'épargne pour un plan. |
| `begin` | 0 quand les paiements tombent en fin de période (par défaut), 1 en début (loyer, la plupart des salaires). |

**Le solveur de valeur temps de l'argent.** Cinq fonctions répondent
un champ quand les quatre autres sont donnés. Chaque nom dit quel
champ il répond :

| Fonction | Répond |
|---|---|
| `tvm_pmt(n, r, pv, fv)` | la mensualité |
| `tvm_n(r, pv, pmt, fv)` | le nombre de périodes |
| `tvm_i(n, pv, pmt, fv)` | le taux par période (le seul nom qui garde l'ancienne lettre ; le taux lui-même s'écrit toujours `r`) |
| `tvm_pv(n, r, pmt, fv)` | la valeur actuelle |
| `tvm_fv(n, r, pv, pmt)` | la valeur finale |

Le prêt hypothécaire classique à 8 % : 360 mensualités de 733,76
pour un prêt de 100 000 :

```epher
tvm_pmt(360, 0.08/12, -100000, 0)
```

```text
733.764573879
```

L'intérêt payé sur toute la durée, c'est la mensualité fois son
nombre moins le prêt :

```epher
tvm_pmt(360, 0.08/12, -100000, 0) * 360 - 100000
```

```text
164155.246597
```

`tvm_i` relit le taux à partir d'une mensualité annoncée (un peu
sous 8 %/12, parce que 733,76 est arrondi) :

```epher
tvm_i(360, -100000, 733.76, 0)
```

```text
0.00666661199068
```

`tvm_n` répond « combien de temps ». En payant 900 par mois au lieu
du minimum :

```epher
tvm_n(0.08/12, -100000, 900, 0)
```

```text
203.163223431
```

Environ 203 mois au lieu de 360. Et l'offre de la banque se vérifie
d'elle-même : un prêt de 100 000 à 5 % avec 536,82 par mois, c'est
bien 30 ans :

```epher
tvm_n(0.05/12, 100000, -536.82, 0)
```

```text
360.002521488
```

(Attention aux signes inversés : ici le prêt est de l'argent reçu,
donc positif, et les mensualités sont négatives.)

`tvm_fv` fait fructifier un plan d'épargne : 200 par mois pendant
40 ans à 6 % :

```epher
tvm_fv(480, 0.06/12, 0, -200)
```

```text
398298.146866
```

`tvm_pv` évalue un flux de paiements : ce qu'un fonds doit détenir
aujourd'hui pour verser 1 500 par mois pendant 20 ans à 5 % :

```epher
tvm_pv(240, 0.05/12, 1500, 0)
```

```text
-227287.969611
```

La réponse est négative car acheter le fonds est de l'argent qui
sort aujourd'hui. Dans l'autre sens, combien mettre de côté chaque
mois pour atteindre un objectif, on interroge `tvm_pmt` avec
l'objectif en `fv` : 50 000 en dix ans à 5 % coûtent 322 par mois :

```epher
tvm_pmt(120, 0.05/12, 0, -50000)
```

```text
321.994242862
```

Chacune des cinq accepte un dernier argument facultatif `begin` : 0
signifie des paiements en fin de période (par défaut), 1 au début
(annuité due, un loyer, la plupart des salaires). Payées en début
de période, les mensualités portent intérêt une période de plus, et
la mensualité du prêt baisse un peu :

```epher
tvm_pmt(360, 0.08/12, -100000, 0, 1)
```

```text
728.90520584
```

La recherche de taux couvre jusqu'à 100 % par période et celle de
durée jusqu'à dix millions de périodes ; un problème hors de ces
portées (ou un jeu de signes qui ne s'équilibre jamais) renvoie une
erreur de domaine qui dit ce qu'elle a tenté.

**Amortissement.** `amort(p, r, n, k)` est le solde restant une fois
k paiements du prêt effectués : `p` est le capital (le montant
emprunté), `r` le taux par période, `n` le nombre total de paiements
du prêt, `k` combien sont faits. Un prêt neuf (k = 0) montre le
capital, un prêt remboursé (k = n) zéro :

```epher
amort(100000, 0.08/12, 360, 120)
```

```text
87724.7039064
```

Après dix ans du prêt à 8 %, il reste 87 725 à devoir. Une boucle
(1.10) en fait le tableau d'amortissement, une ligne tous les cinq
ans :

```epher
for k in 0 to 360 step 60 do amort(100000, 0.08/12, 360, k)
```

```text
{100000, 95069.8567174, 87724.7039064, 76781.5595143, 60477.9628062, 36188.1192209, 0}
```

**Intérêts.** `simple_interest(p, r, t)` vaut `p*r*t` et
`compound_interest(p, r, n)` vaut `p*(1+r)^n - p` ; `p` est le
capital, `r` le taux (annuel dans le premier, par période dans le
second), `t` les années et `n` les périodes. Tous deux répondent
l'intérêt gagné, pas le solde :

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

Le solde lui-même est une arithmétique simple, c'est tout l'intérêt
des nombres simples :

```epher
1000 * 1.05 ^ 2
```

```text
1102.5
```

Deux taux du quotidien, bâtis pareil. Le taux annuel effectif d'un
taux nominal de 6 % capitalisé chaque mois, et le temps de
doublement de la règle des 72 à 6 % :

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

**Analyse de flux de trésorerie.** `npv(r, flows)` actualise une
liste de flux au taux `r` par période : `flows[1]` est le décaissement d'aujourd'hui,
le reste arrive à un période d'écart. `irr(flows)` trouve le taux où
la valeur actuelle nette s'annule. Payer 100 aujourd'hui et recevoir
60 pendant chacune des deux années suivantes :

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

Le placement rapporte 13,07 %. (`500/121` est l'affichage en
fraction exacte d'epher, 1.14 : la valeur dont le décimal se répète ;
`dec(500/121)` écrit 4.13223140496.) La règle de décision : prenez
le projet quand `npv` à votre taux plancher est positif, c'est-à-dire
quand `irr` bat le taux plancher. Avec un plancher de 15 %, celui-ci
échoue :

```epher
npv(0.15, {-100, 60, 60})
```

```text
-1300/529
```

Une liste de flux dont les termes ne changent jamais de signe n'a
pas de taux qui ait du sens ; `irr` renvoie une erreur de domaine.

**Des lignes de tous les jours.** Le taux de croissance annuel
composé d'un placement passé de 1 000 à 2 400 en cinq ans, et le
rendement réel d'un 7 % nominal contre 2 % d'inflation (encore
l'affichage en fraction exacte ; `dec(5/102)` donne
0.0490196078431) :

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

La collection de scripts livre 42 scripts de finance prêts à
l'emploi bâtis sur ces dix fonctions, quatre dossiers : intérêts,
investissement, prêts et épargne, chacun avec une transcription
vérifiée contre le moteur (scripts.html les liste avec des résumés d'une ligne).

## 2. L'application web (PWA)

### 2.1 L'ouvrir

L'application web se trouve à l'adresse :

```text
https://epher.org/pwa/
```

Aucune installation n'est nécessaire. Elle fonctionne dans tout navigateur
moderne, sur ordinateur, téléphone ou tablette.

Ce guide est également intégré à l'application : ouvrez **Help → In-app user guide**
dans la barre de menus (touchez **☰** sur un téléphone) pour le lire dans
l'application, dans la langue actuelle de l'application. Touchez n'importe
quel exemple de ce guide pour le charger dans le champ de saisie. **Aide → Constantes** ouvre l'explorateur de constantes : toutes les constantes groupées (Mathématiques, Astronomie, Physique, Chimie), chacune avec sa valeur et une brève description ; touchez-en une pour insérer son nom dans le champ de saisie, et la zone de recherche filtre la liste.

### 2.2 Votre premier calcul

1. Cliquez sur le champ de texte (il est déjà focalisé au chargement).
2. Tapez une expression, par exemple `2 + 3 * 4`.
3. Appuyez sur **Entrée** ou cliquez sur le bouton **=**.

Le résultat apparaît en grand sous le champ. Tout le chapitre 1 fonctionne
ici, y compris variables, fonctions et scripts. Quand un script produit
Une réponse courte et unique reste sur cette ligne. Une réponse plus
longue - la sortie d'un script avec plusieurs réponses, un tableau, un
long nombre - apparaît dans le volet de résultats, le volet qui montre
aussi les graphiques, avec une réponse par ligne ; sur un téléphone le
volet s'amène tout seul à l'écran. Une icône de copie se trouve juste à gauche de la réponse : appuyez-y et les valeurs de la réponse arrivent dans le presse-papiers, une par ligne ; les longues réponses du volet de résultats se copient de la même façon. Le volet lui-même se lit bien : les échos de préparation d'un script s'affichent en grisé sous les résultats étiquetés, la dernière ligne étiquetée porte la réponse, les matrices deviennent des grilles alignées, les verdicts portent une coche, et le bouton Nombres courts affiche les valeurs à six chiffres significatifs (la valeur complète au survol) ; la copie envoie toujours les valeurs telles quelles.

Pendant que vous tapez un nom, une liste de suggestions apparaît sous le champ : les flèches déplacent la sélection, **Entrée** ou **Tab** accepte, **Échap** referme, et un clic accepte sans quitter le clavier. Chaque suggestion porte une courte description de la fonction ou de la constante. **F1** affiche la même description pour le mot sous le curseur dans la barre d'aide au-dessus du clavier. Si le premier caractère saisi dans un champ vide est un opérateur (`+ - * / ^ % !`), epher insère `ans` pour vous : la ligne continue depuis le résultat précédent.

Le clavier à l'écran tape pour vous, exactement comme si vous appuyiez sur les touches. Ses banques couvrent tout le langage : `123` chiffres et opérateurs, `trig`, `ƒ` fonctions, `nΣ` nombres et statistiques, `data` matrices, listes et chaînes (la banque qui tape `[[1, 2], [3, 4]]`, `{1, 2, 3}` et `"text"`), `0x` conversions et bases, `dist` familles de régression et de distribution, `$` finance, `π∇` constantes et commandes de graphique, et `☉` astronomie (la seule banque qui défile). Chaque fonction de ce guide est sur une touche quelque part. Activez **key hints** (le bouton **?**) pour légender chaque touche, ou posez le doigt sur une touche pour lire ce qu'elle fait.

Le menu **Paramètres** (l'icône d'engrenage, ou **☰ → Paramètres** sur un téléphone) contient trois groupes. **Thème** et **Langue** font ce que leurs noms indiquent. **Résultats** façonne l'affichage des réponses : fractions exactes (activées par défaut, donc `1 / 3` s'affiche `1/3`), notation (Auto, scientifique ou ingénieur) et séparateurs de milliers. Ce ne sont que des réglages d'affichage ; les valeurs restent des nombres ordinaires.

### 2.3 Historique

Chaque calcul est ajouté à la liste d'historique sous le résultat, pour que
vous puissiez remonter et voir ce que vous avez fait. Les entrées les plus
récentes apparaissent en haut, et l'icône de corbeille à gauche du
titre **Historique** la vide (dans le terminal, Ctrl+L ou un clic sur la
même icône). L'historique est conservé tant que la page est ouverte.
Relancer la même ligne à la suite n'ajoute pas de seconde copie, et la
liste garde les 1 000 lignes les plus récentes. Pour la vider au clavier
sur toute surface, tapez `clear history` ; vos fonctions, constantes et
variables restent (c'est ce que `reset` oublie, et `reset` garde
l'historique).

Chaque entrée est délimitée par de fines règles : une expression sur une ligne occupe une ligne, et un script multi-lignes est une entrée qui affiche toutes ses lignes. Cliquez sur une entrée pour la recharger dans le champ de saisie et la réexécuter.

Champ de saisie vide, les touches fléchées parcourent l'historique : **↓**
charge l'entrée la plus récente, **↓** encore la précédente, et **↑** revient
vers la plus récente. La ligne en surbrillance dans la liste montre où vous
en êtes, et **↑** depuis l'entrée la plus récente vide le champ. Le
parcours s'arrête dès que vous modifiez le texte, et les flèches déplacent à
nouveau le curseur.

### 2.4 Les graphiques

Tapez `graph` suivi d'une expression et appuyez sur **Entrée** :

```epher
graph x ^ 2
```

epher échantillonne la courbe y = f(x) de x = −10 à x = 10 et la dessine
sous le champ de saisie, sur une grille aux axes étiquetés. Vous pouvez
tracer n'importe quelle expression, y compris vos propres fonctions :

```epher
def f(x) = x ^ 3
graph f(x)
```

Chaque ligne `graph` ajoute une autre courbe au même tracé, chacune avec
sa propre couleur. Les courbes sont toutes pleines, et ce sont la
légende et les étiquettes qui les distinguent sans couleur. `graph clear` vide le tracé, et un bouton **Clear graph** en haut
du panneau graphique fait la même chose pour les courbes et les surfaces 3D
à la fois. La TUI conserve la commande dans son menu **Graph**.

En haut du panneau de graphique, à côté de **Clear graph**,
**Copy SVG** et **Save PNG**, la barre d'outils permet de masquer la
liste des points d'intérêt et les points mis en évidence sur le tracé
lui-même. Juste au-dessus de chaque tracé se trouve une bande de
curseurs nommés par une icône, les mots étant dans leur info-bulle :
l'épaisseur du trait (0 à 4 par pas de 0.1 pour les courbes 2D, 0 à
0.4 par pas de 0.05 pour les tracés 3D, avec 0.2 par défaut - seul le
curseur du type affiché est visible, et chaque type mémorise sa propre
valeur), plus le zoom sur chaque tracé et, sur les vues 3D et solaires,
la vitesse de rotation horizontale et verticale. Appuyer sur l'icône
d'un curseur le ramène à sa valeur par défaut. Chaque entrée de légende
a une case à cocher, cochée par défaut : la décocher masque une courbe,
une surface 3D, une courbe de l'espace ou une planète du tracé, de ses
points d'intérêt et de l'export SVG (le Soleil est la seule entrée sans
case à cocher : il est toujours affiché).

```epher
graph x ^ 2
graph x ^ 3
```

Les points où l'expression n'a pas de valeur (une division par zéro, par
exemple) sont ignorés, laissant un vide dans la courbe. Un saut qui
est en réalité une asymptote verticale n'est jamais dessiné comme une
ligne de liaison.

#### 2.4.1 Ce que vous pouvez tracer

Un domaine de votre choix :

```epher
graph sin(x) from 0 to 2*pi
```

Courbes paramétriques (t va de 0 à 2π) :

```epher
graph param 2*cos(t), 3*sin(t)
```

Courbes polaires :

```epher
graph polar 1 + cos(theta)
```

Régions : `y <` ombrage la zone sous la courbe, `y >` ombrage celle du dessus :

```epher
graph y < x ^ 2
```
#### 2.4.2 Lire le tracé

**Suivi :** déplacez le pointeur sur le tracé, ou focalisez-le et
appuyez sur les touches fléchées. Le point le plus proche d'une
courbe est marqué, avec ses coordonnées affichées sous le tracé.

**Points d'intérêt :** après chaque commande graph, epher trouve les
racines et les extremums de chaque courbe et les intersections entre
courbes, les marque sur le tracé et les liste en dessous :

```text
root (-1, 0)   minimum (0, 0)   root (1, 0)
```

**Tableaux :** la commande `table` affiche un tableau de valeurs (les
lignes où l'expression n'a pas de valeur restent vides) :

Une clause facultative `derivative <expression>` ajoute une
troisième colonne, la dérivée numérique de cette expression en chaque
x :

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

Les cellules du tableau suivent les réglages des résultats :
avec les fractions exactes activées (par défaut), une valeur qui est
une fraction simple s'affiche comme telle, `table x / 3 from 0 to 1
points 4` liste `1/3` au lieu de `0.333`.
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

Deux clauses de plus couvrent le reste du travail. `values <liste>` prend la colonne x d'une liste de données au lieu d'une grille régulière : donnez-lui vos données et voyez-les transformées :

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

Et `exact` / `approx` imposent l'affichage des cellules pour une table : `exact` montre les fractions simples quand elles tombent juste, `approx` montre les décimales ; chacun remplace les réglages de résultats pour cette seule commande.

#### 2.4.3 Curseurs et exportation

Définissez une constante, utilisez-la dans un tracé, et un curseur
apparaît sous le tracé. Faites-le glisser (ou déplacez-le avec les
touches fléchées) et chaque courbe se redessine :

```epher
const a = 1
graph a * x ^ 2
```

Tout tracé se zoome de la même façon : faites défiler la molette de la souris dessus (ou pincez sur un écran tactile) pour zoomer et dézoomer, et le curseur de zoom au-dessus du tracé suit le mouvement. Les tracés de données - nuage de points, histogramme et boîte à moustaches - se zooment exactement comme les courbes.

**Copier le SVG** copie le tracé actuel comme une image SVG autonome à
coller dans des documents. Les couleurs sont intégrées et le fond est
transparent, si bien qu'il se pose sur n'importe quelle page, diapositive
ou document. **Enregistrer le PNG** enregistre la même image en bitmap au double de sa taille, pour des courbes bien nettes, avec le même fond transparent ; l'application de bureau demande où la placer, l'application web l'enregistre dans vos téléchargements (ou le demande, quand le navigateur le permet). Les rangées de curseurs et les constantes animées se
trouvent directement sous le tracé, au-dessus de la liste des points
d'intérêt. Un curseur animé est un vrai contrôle : saisissez son
indicateur et faites-le glisser vers une nouvelle valeur (la saisie
arrête d'abord l'animation), ou déplacez-le avec les touches fléchées
pendant qu'il est focalisé.

#### 2.4.4 Surfaces 3D

`graph3d` trace une surface z = f(x, y) sur un domaine carré (de −5 à 5,
ou votre `from a to b`) :

```epher
graph3d x ^ 2 - y ^ 2
```

Les lignes de maillage les plus proches de vous sont dessinées plus
marquées, si bien que la forme se lit en profondeur. Plusieurs lignes
`graph3d` se superposent, comme les courbes, et `graph3d clear` vide le
tracé. Faites pivoter la vue en faisant glisser, ou focalisez le tracé et
utilisez les touches fléchées. L'interface de terminal dessine la même
surface sous forme de filaire ASCII, que les touches fléchées font
pivoter.

Les courbes de l'espace se tracent avec `param` : `graph3d param cos(t), sin(t), t` dessine une hélice sur l'intervalle de t que vous donnez (`from 0 to 6.28318`), ou de 0 à 2pi par défaut. Même panneau, même rotation, zoom et animation.
#### 2.4.5 Animation

Chaque curseur a un bouton de lecture. Il fait avancer sa constante sur
toute la plage du curseur, puis boucle : l'indicateur parcourt toute la
piste et revient au début quand il atteint le bout. C'est la façon standard dont
les calculatrices animent : vous animez un paramètre, et tout ce qui
l'utilise bouge.
Appuyez de nouveau sur le bouton pour mettre en pause.

Une variable "temps" n'est qu'une constante que vous animez :

```epher
const t = 0
graph sin(x - t)
```

Lancer la lecture du curseur de t fait voyager l'onde. Les surfaces 3D
s'animent de la même façon. Définissez d'abord une constante, puis lancez
la lecture de son curseur :

```epher
const a = 1
graph3d sin(a * (x ^ 2 + y ^ 2)) from -3 to 3
```

Dans l'interface de terminal, la barre
d'espace démarre et arrête l'animation.

### 2.5 L'installer et l'utiliser hors ligne

L'application web est une *progressive web app* : après une visite elle
fonctionne entièrement hors ligne, et vous pouvez l'installer comme une
application normale.

- **Chrome, Edge ou Android :** cliquez sur l'icône d'installation dans la
  barre d'adresse (ou *Installer l'application* dans le menu du navigateur),
  puis confirmez.
- **iPhone / iPad (Safari) :** touchez **Partager** → **Ajouter à l'écran
  d'accueil**.
- **Autres navigateurs :** cherchez *Installer* ou *Ajouter à l'écran
  d'accueil* dans le menu.

Une fois installée, lancez-la depuis votre écran d'accueil ou votre liste
d'applications. Elle s'ouvre instantanément, même sans connexion internet.

### 2.6 Ce que l'application web ne fait pas

L'application web conserve votre travail dans la session en cours : elle
évalue des expressions, les trace (section 2.4) et garde un historique.
Les commandes **save**, **save script** et **language** fonctionnent dans
les versions bureau, ligne de commande et terminal (chapitres 3, 4 et 5)
. Dans l'application web, elles répondent par une note indiquant que
l'enregistrement y est possible. Votre activité récente est
retenue : l'historique, vos variables et fonctions et la dernière
réponse survivent à la fermeture de l'application, conservés dans ce
seul navigateur.

## 3. L'application de bureau

L'application de bureau est une fenêtre normale autour de la même
application web. Tout le chapitre 2 s'applique ; seule l'installation et le
lancement diffèrent.

### 3.1 Installation

Téléchargez un installateur pour votre système depuis le site web de epher :

- **Windows :** lancez `epher-windows-x86_64.exe`. L'installateur met `epher`
  dans votre PATH. Ouvrez une nouvelle fenêtre CMD ou PowerShell et
  `epher "2 + 2"` fonctionne. Comme la compilation n'est pas signée,
  choisissez *Plus d'informations* → *Exécuter quand même* au premier
  lancement.
- **macOS :** ouvrez `epher-macos-aarch64.dmg` et glissez epher dans
  Applications. Comme la compilation n'est pas signée, macOS peut bloquer
  le premier lancement : autorisez l'app via *Ouvrir quand même* dans
  Réglages → *Confidentialité et sécurité*.
- **Linux (Debian/Ubuntu) :** le paquet `.deb`

```sh
sudo apt install ./epher-linux-x86_64.deb
```

- **Linux (Fedora/RHEL) :** le paquet `.rpm`

```sh
sudo dnf install ./epher-linux-x86_64.rpm
```

- **Linux (toute distribution, Arch compris) :** l'AppImage. Rendez-la
  exécutable et lancez-la :

```sh
chmod +x epher-linux-x86_64.AppImage
./epher-linux-x86_64.AppImage
```

**Ou installez depuis un dépôt ou une boutique**: les mises à jour
arrivent ensuite avec votre gestionnaire de paquets. Sur Debian/Ubuntu :

```sh
curl -fsSL https://epher.org/apt/KEY.gpg | sudo tee /etc/apt/keyrings/epher.gpg >/dev/null
curl -fsSL https://epher.org/epher.sources | sudo tee /etc/apt/sources.list.d/epher.sources >/dev/null
sudo apt update && sudo apt install epher
```

Sur Fedora :

```sh
curl -fsSL https://epher.org/epher.repo | sudo tee /etc/yum.repos.d/epher.repo >/dev/null
sudo dnf install epher
```

Des builds ARM64 du `.deb`, du `.rpm` et de l'AppImage sont sur la page de téléchargement.

Chaque installateur contient *tout* epher : l'application de bureau, la ligne
de commande (chapitre 4) et l'interface de terminal (chapitre 5), sous la
forme de l'unique commande `epher`. Sur Linux, le paquet installe `epher`
dans `/usr/bin`.

### 3.2 Utilisation

Lancez epher comme n'importe quelle application. Vous obtenez une fenêtre
avec la même interface que l'application web : tapez une expression,
appuyez sur **Entrée** ou cliquez sur **=**, et lisez le résultat. Les
graphiques fonctionnent aussi ici. `graph x ^ 2` dessine dans la fenêtre
(chapitre 2.4). La fenêtre se redimensionne librement. La barre de menus
comprend **Help → In-app user guide**, le même guide que cette page, avec des
exemples à charger d'un toucher.

Vous pouvez aussi l'ouvrir depuis un terminal : un `epher` sans argument (ou
`epher gui`) lance l'application de bureau. Sur macOS, utilisez le bouton
**Install the epher command** dans l'application pour mettre `epher` dans le
PATH de votre terminal.

### 3.3 Stockage : un seul magasin partagé avec la CLI et la TUI

L'application de bureau partage son stockage avec les versions ligne de
commande et terminal. Fonctions, constantes, scripts, historique et préférence de
langue vivent au même endroit, `~/.epher` sur votre ordinateur (ou
`EPHER_STORE_DIR`, chapitre 4.6), et tout ce qui est enregistré dans une
version est disponible dans les autres :

```text
def area(w, h) = w * h
save area
```

Définissez `area` dans l'application de bureau, `save`ez-la, fermez la
fenêtre. Puis ouvrez la CLI et `area(3, 4)` fonctionne. Ça marche aussi
dans l'autre sens : les fonctions et scripts enregistrés dans la CLI ou la
TUI sont déjà là à l'ouverture de la fenêtre, y compris les variables
définies par des scripts enregistrés. Les commandes `save`, `save script`
et `language` du chapitre 4 fonctionnent exactement pareil ici.

Les commandes que vous tapez dans la CLI, le REPL, la TUI ou
l'application de bureau rejoignent toutes le même historique, et la
session voyage aussi : les variables que vous affectez et la valeur
`ans` vous suivent d'une version à l'autre. Le stockage partagé est
vivant : lorsque deux versions sont ouvertes en même temps, un changement
dans l'une se reflète immédiatement dans l'autre (l'application de bureau
et la TUI observent le stockage et se rafraîchissent toutes seules).

> L'application web dans le navigateur est la seule version qui n'utilise
> pas ce stockage : chaque session vit isolée (chapitre 2.6).

## 4. La ligne de commande (CLI)

La CLI est le côté texte du même programme `epher` que l'application de
bureau. Elle a trois modes : l'évaluation à usage unique, les scripts en
pipeline, et une session interactive pour un travail plus long.

Pour obtenir de l'aide à tout moment, lancez `epher --help` (toutes les
commandes, avec des exemples) ou `epher help` (le manuel complet ; sur les
paquets Linux, c'est la page `man epher`).

Chaque installateur embarque toute la collection de scripts - les mêmes
que la page Scripts du site parcourt - et l'installe à côté du programme.
Les commandes de terminal à copier sur le site, dans le README des
scripts et ci-dessous pointent toutes vers ce dossier installé, donc
elles fonctionnent dès qu'epher est installé :

```sh
# Debian, Ubuntu, Fedora (deb, rpm)
epher /usr/lib/epher/scripts/astronomy/moon/full-moons.epher

# Windows (PowerShell)
epher "$env:LOCALAPPDATA\epher\scripts\astronomy\moon\full-moons.epher"

# macOS
epher /Applications/epher.app/Contents/Resources/scripts/astronomy/moon/full-moons.epher
```

### 4.1 Calculs à usage unique

Passez l'expression en argument :

```sh
epher "2 + 3 * 4"
```

```text
14
```

Vous pouvez faire tout ce qui est une seule expression dans le chapitre 1 :

```sh
epher "if 3 > 2 then 10 else 20"
```

```text
10
```

Une expression qui commence par un signe moins fonctionne directement :

```sh
epher "-2 + 5"
```

```text
3
```

Le mode à usage unique est fait pour les scripts, d'une simple expression
jusqu'à un programme complet. La valeur de chaque instruction s'affiche sur
sa propre ligne :

```sh
epher "x = 10; x + 5"
```

```text
10
15
```

Les instructions reliées par des retours à la ligne fonctionnent de la même
façon dans l'argument. Tout le chapitre 1 est disponible : variables,
fonctions, boucles, tout. Les lignes partagent une session, comme un
script en pipeline (section 4.2).

### 4.2 Scripts en pipeline

`epher -` lit des expressions depuis l'entrée standard, ligne par ligne,
comme on utilise les langages de script dans les pipelines :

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

Tout le chapitre 1 fonctionne, et les lignes partagent une session : une
fonction définie tôt est disponible plus tard, et `save` écrit dans le même
magasin que d'habitude. Les erreurs s'affichent et le script continue.
Une ligne peut relier plusieurs instructions avec `;`. Retours à la ligne
et `;` signifient la même chose partout dans epher.


Un fichier fonctionne pareil : `epher plots/sine.epher` exécute chaque ligne du fichier dans l'ordre et affiche chaque résultat. L'argument est traité comme un fichier quand il désigne un fichier existant et contient un `.`, un `/` ou un `\` - `epher x` évalue donc toujours le nom `x`. Donnez aux fichiers script le type de fichier `.epher` : c'est le genre de fichier que l'extension d'éditeur epher ouvre avec des réponses en direct (chapitre 6), et tous les scripts fournis avec epher l'utilisent.
### 4.3 La session interactive (REPL)

Lancez-la avec `epher repl` :

```sh
epher repl
```

> Un `epher` sans argument ouvre l'application de bureau (chapitre 3).

epher affiche son invite et attend :

```text
epher>
```

Tapez maintenant n'importe quoi du chapitre 1, une ligne à la fois. Les
variables gardent leur valeur d'une ligne à l'autre :

```text
epher> x = 5
= 5
epher> x ^ 2
= 25
```

L'invite s'édite comme un shell : les flèches gauche et droite se
déplacent dans la ligne, haut et bas parcourent les lignes antérieures
(les sessions partagent un historique, les lignes d'hier sont à une
pression de flèche vers le haut, chaque ligne revient comme l'expression
que vous avez tapée, prête à être modifiée et relancée), Ctrl-C abandonne
la ligne en cours pour une invite neuve, Ctrl-L vide l'historique, et
Ctrl-D termine la session.

La commande `table` (section 2.4.2) affiche ici aussi un tableau de
valeurs :

```text
epher> table x ^ 2 from -2 to 2 points 5
         x           y
        -2           4
        -1           1
         0           0
         1           1
         2           4
```

Les lignes `graph` fonctionnent aussi ici : les courbes s'accumulent au
fil des lignes, et `graph save plot.svg` écrit la même image SVG que le
bouton **Copier le SVG** de l'application web. `graph3d
save fichier.svg` enregistre une surface 3D de la même façon. Ces mêmes
lignes fonctionnent en évaluation unique et en scripts injectés :
`epher "graph sin(x); graph save plot.svg"` est un tracé complet en une
seule commande.

Chaque réponse s'affiche sous la forme `= résultat`. Pour quitter, tapez
`quit` (ou `exit`) :

```text
epher> quit
```

Votre historique est mémorisé : la prochaine fois que vous lancez
`epher repl`, les lignes de la session précédente sont toujours là.
`clear history` le vide (Ctrl-L fait de même) sans toucher à vos
fonctions, constantes ou variables enregistrées.


La commande `load` exécute un script - un chemin de fichier ou le nom d'un script enregistré avec `save script` - ligne par ligne, exactement comme si vous veniez de le taper :

```text
epher> load plots/sine.epher
epher> load my_setup
```
### 4.4 Enregistrer fonctions, constantes et scripts

Définissez une fonction, puis enregistrez-la :

```text
epher> def fib(n) = if n <= 1 then n else fib(n - 1) + fib(n - 2)
epher> save fib
saved fib
```

La commande `save fib` enregistre la fonction sur le disque. La prochaine
fois que vous lancez `epher`, `fib` est déjà définie :

```text
epher> fib(10)
= 55
```

Les constantes s'enregistrent pareil : `save` sur le nom de la constante :

```text
epher> const tax = 0.2
epher> save tax
saved tax
```

Pour enregistrer un script complet (la dernière ligne tapée) utilisez
`save script` :

```text
epher> x = 0; while x < 5 do x = x + 1; x
= 5
epher> save script count_to_five
saved script count_to_five
```

Les scripts enregistrés s'exécutent automatiquement au démarrage de epher,
donc tout ce qu'ils définissent est prêt pour vous.


Vous pouvez aussi charger un script enregistré à la demande avec `load count_to_five`, ou le garder en fichier simple et lancer `load count_to_five.epher` ; `epher count_to_five.epher` l'exécute directement en ligne de commande (section 4.2).
### 4.5 Changer la langue de l'interface

La langue de l'interface est choisie parmi les langues configurées sur votre
appareil. Pour la remplacer, tapez `language` suivi de l'un de : `en`,
`zh-CN`, `hi`, `es`, `fr`, `ar`, `de`, `pt` :

```text
epher> language fr
language set to fr
```

Le choix est mémorisé pour la prochaine fois. Notez : la langue que vous
*tapez*, le langage des expressions, est toujours la même, quelle que soit
la langue de l'interface.

### 4.6 Où vivent vos données

Les fonctions, scripts, l'historique et votre choix de langue sont stockés
dans un dossier de votre ordinateur :

```text
~/.epher
```

Supprimez ce dossier pour repartir de zéro. Pour utiliser un autre
emplacement, définissez la variable d'environnement `EPHER_STORE_DIR` avant
de lancer epher :

```sh
EPHER_STORE_DIR=/tmp/my-epher epher repl
```

## 5. L'interface de terminal (TUI)

La TUI est une version plein écran de la session interactive, dans votre
terminal. Elle fait partie du même programme `epher`. Lancez-la avec :

```sh
epher tui
```

### 5.1 L'écran

L'écran est divisé en panneaux :

- **Expression** : le champ de saisie (en haut). Shift+Entrée commence
  une nouvelle ligne ; les touches fléchées ou un clic de souris
  déplacent le curseur dans le texte.
- Le **résultat** courant juste en dessous.
- **Historique** : chaque ligne saisie, avec sa réponse.
- **Graphique** : le tracé de la commande `graph` (en bas).
- Une ligne d'aide affiche les raccourcis clavier.

### 5.2 Touches

| Touche | Action |
|---|---|
| Taper | ajouter à l'expression au curseur |
| **Entrée** | évaluer tout le script (une saisie multiligne s'exécute comme un seul élément d'historique) |
| **Shift+Entrée** | commencer une nouvelle ligne |
| **← → ↑ ↓** | déplacer le curseur dans le texte ; saisie vide, **↓** rappelle la ligne d'historique la plus récente et **↑ ↓** parcourent ensuite la liste (la ligne en surbrillance montre où vous en êtes ; **↑** depuis la plus récente vide la saisie) |
| **Échap** | effacer la ligne de saisie |
| **F1** | décrire la fonction sous le curseur (dans la ligne de résultat) |
| **Ctrl+C** | quitter |
| **q** | quitter (quand la saisie est vide) |
| **← →** / **Maj+↑ ↓** | faire pivoter la vue 3D (quand la saisie est vide) |
| **Espace** | démarrer/arrêter l'animation (quand la saisie est vide) |
| **F9** | ouvrir les menus (Fichier, Édition, Graphique, Paramètres, Aide) |
| **Tab** | activer le clavier toujours visible (ou l'historique, depuis le clavier) ; changer de groupe (**Esc** revient à la saisie) |
| **Souris** | cliquez les menus et leurs entrées, les cellules et onglets du clavier, les lignes de l'historique (charge l'expression) ; faites glisser le panneau du graphique pour orbiter (3D) ou déplacer (2D), la molette zoome, un double-clic réinitialise la vue |
| **Ctrl+L** | effacer l'historique |

Le menu **Aide** ouvre le guide intégré, l'aide des touches du clavier et un explorateur de constantes : les constantes groupées, les flèches choisissent une ligne, **Entrée** insère son nom dans l'expression au curseur et **Échap** ferme.

Les groupes du clavier couvrent toutes les fonctions, constantes et
commandes du langage, dans l'ordre des onglets du clavier web :
**trig**, **fn**, **num**, **data**, **dist**, **fin**, **0x**,
**var** et **astro** (le groupe des chiffres est **123**). Le groupe 0x contient les conversions exactes et de base (`frac`,
`dec`, `big`, `bin`, `oct`, `hex`) et la factorielle `!`. Les flèches
déplacent la sélection, **Entrée** insère le token et **Tab** change de
groupe. Un opérateur au début d'une ligne vide (ou inséré depuis le clavier) ajoute `ans` devant : la ligne continue depuis le résultat précédent.

Le menu **Paramètres** propose les mêmes choix d'affichage des résultats que l'application web (fractions exactes, notation, séparateurs de milliers), à côté des lignes thème et langue.

### 5.3 Les graphiques

Tapez `graph` suivi d'une expression, puis appuyez sur **Entrée** :

```epher
graph x ^ 2
```

epher échantillonne la courbe de x = −10 à x = 10 et la dessine sous
forme de graphique ASCII dans le panneau Graph ; la légende au-dessus du
tracé nomme ce qui est tracé.

`graph clear` vide le tracé, et le menu **Graph** fait de même ; le menu
**Help** ouvre ce guide dans la TUI (les touches fléchées font défiler,
**Esc** ferme). Le menu **Settings** peut masquer les points d'intérêt
listés sous le tracé.

Vous pouvez tracer n'importe quelle expression, y compris vos propres
fonctions. Définissez-en d'abord une, puis tracez-la :

```epher
def f(x) = x ^ 3
graph f(x)
```

Chaque ligne `graph` ajoute une courbe au tracé, dessinée avec son propre
symbole (`o`, `x`, `+`, `*`) ; `graph clear` vide le tracé. La même
grammaire que dans l'application web s'applique : un domaine
(`graph sin(x) from 0 to 2*pi`), des courbes paramétriques
(`graph param 2*cos(t), 3*sin(t)`), des courbes polaires
(`graph polar 1 + cos(theta)`) et des régions (`graph y < x ^ 2` ombrage
la zone sous la courbe).

Les points où l'expression n'a pas de valeur (par exemple la division par
zéro) sont simplement ignorés, laissant un vide dans le tracé. Après
chaque commande graph, la TUI liste les points d'intérêt (racines,
extremums et intersections) sous le tracé. La commande `table`
(section 2.4.2) fonctionne ici aussi.

`graph3d x ^ 2 - y ^ 2` trace une surface 3D sous forme de filaire ASCII.
Faites-la pivoter avec ← → (et Maj+↑ ↓ pour l'inclinaison) tant que la
saisie est vide, et appuyez sur la barre d'espace pour animer une
constante à curseur (section 2.4.5). La ligne d'aide du bas n'affiche
les indications de rotation et d'espace que lorsqu'une surface 3D ou une
courbe animable est affichée, et l'indication d'historique quand la
saisie est vide et que l'historique contient une ligne.

`graph save plot.svg` écrit le tracé actuel comme la même image SVG que
le bouton **Copier le SVG** de l'application web ; `graph3d
save fichier.svg` enregistre le maillage 3D sous l'angle où vous le
regardez.

### 5.4 Enregistrement et persistance

La TUI partage son stockage avec la CLI : tout ce qui est enregistré dans
l'une est disponible dans l'autre. Les fonctions, scripts, historique et la
préférence de langue vivent dans `~/.epher` (chapitre 4.6), et les mêmes
commandes `save`, `save script` et `language` fonctionnent ici.

## 6. Dans votre éditeur et vos notes

L'extension epher apporte le langage dans l'éditeur où vous écrivez déjà : VS Code, VSCodium, Cursor, les IDE JetBrains, Visual Studio, Neovim, Vim, Emacs, Sublime Text, Zed, Eclipse, et l'application de notes Obsidian. Vous écrivez un script dans un fichier, et la réponse de chaque instruction apparaît à côté pendant que vous tapez. Rien d'autre à installer que l'extension, rien à appuyer d'abord : l'éditeur est la calculatrice.

### 6.1 Ce que c'est

Installez l'extension (section suivante) et ouvrez un fichier dont le nom se termine par `.epher`, par exemple `triangle.epher`. Cette terminaison est le *type de fichier*, et c'est comme ça que l'éditeur sait que le fichier est du epher. Tapez n'importe quoi du chapitre 1, ligne par ligne, et les réponses apparaissent au fil de la frappe :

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


epher écrit chacune de ces trois réponses à la fin de sa propre ligne : `= 3` après la première, `= 4` après la deuxième, `= 5` après la troisième. Cinq choses travaillent pendant que vous tapez :

- **Les réponses à côté des lignes.** La valeur de chaque instruction se trouve à la fin de la ligne qui l'a produite, et change dès que la ligne change.
- **Les erreurs soulignées.** Une erreur de syntaxe est soulignée au token exact, et un calcul faux affiche le même message que la calculatrice (section 1.16).
- **La signature au survol.** Posez le pointeur sur un nom pour voir ce qu'il attend : une fonction ou une constante intégrée montre sa signature et une courte description, votre propre fonction montre sa définition, et votre propre constante sa valeur actuelle.
- **Complétion et extraits.** Pendant que vous tapez un nom, une liste propose les fonctions et constantes intégrées, vos propres définitions, les mots-clés, et des extraits pour les formes courantes : `def`, `for`, `if`, `while`, `solve`, une liste, une matrice.
- **Les unités colorées comme des unités.** Dans `2 m`, le `m` est une unité, pas une variable, et il est coloré comme tel.

### 6.2 Installation

Installez l'extension pour votre éditeur comme vous installez n'importe quelle extension. Les éditeurs se répartissent en trois groupes, selon l'origine du moteur :

| Éditeurs | Ce que vous installez | Ensuite |
|---|---|---|
| VS Code, VSCodium, Cursor, Visual Studio, Obsidian | L'extension ou le plugin, depuis son marché ou son répertoire | Rien : le moteur est dans l'extension, et ça fonctionne hors ligne |
| IDE JetBrains, Sublime Text, Zed | L'extension, de la façon dont votre éditeur installe les extensions | L'extension télécharge le serveur de langage une fois, à la première ouverture d'un fichier epher ; après, tout est local |
| Neovim, Vim, Emacs, Eclipse | Le serveur de langage, `epher-lsp`, une fois, puis la configuration prête à l'emploi | Diagnostics, réponses, survol et complétion suivent |

Le *serveur de langage* est le petit programme qui comprend epher ; l'extension est sa fenêtre dans l'éditeur. Les instructions pas à pas de chaque éditeur, dans toutes les langues, sont sur la page IDE du site :

```text
https://epher.org/ide.html
```


### 6.3 Écrire un fichier script

Un fichier `.epher` est un script (section 1.13) : ses instructions s'exécutent l'une après l'autre depuis le haut, et les sauts de ligne et `;` veulent dire la même chose que dans la calculatrice. Trois choses diffèrent du champ de saisie de la calculatrice.

**Tout le fichier est un seul script, et il s'exécute à nouveau à chaque changement.** Ajoutez une ligne, et chaque réponse du fichier se met à jour, parce qu'epher exécute le fichier à nouveau depuis le haut. Un nom défini à la ligne 3 est connu à la ligne 30, et jamais avant la ligne 3 :

```epher
def hyp(a, b) = sqrt(a ^ 2 + b ^ 2)
hyp(3, 4)
hyp(5, 12)
```

```text
5
13
```


**Un fichier est autonome.** Il part d'une feuille propre : les fonctions, constantes et variables que vous avez enregistrées dans la calculatrice n'y sont pas, et rien de ce que vous tapez dans un fichier n'est enregistré dans la calculatrice (la section 6.6 dit pourquoi). Tout ce dont un fichier a besoin, il doit le définir lui-même.

**Commentaires et mise en page sont à vous.** Prenez des notes comme le montre la section 1.13, avec `//` ou `#` jusqu'à la fin de la ligne, ou `/* ... */` autour d'un bloc qui peut s'étendre sur plusieurs lignes. Un corps `do ... end` peut aussi s'étendre sur plusieurs lignes, et vous pouvez l'indenter comme vous voulez : epher lit la structure, pas les espaces.

### 6.4 Exécuter le script entier

La réponse à côté d'une ligne est courte : une valeur. Une réponse longue, un tableau, un graphique ou toute la transcription appartiennent au **panneau de résultats**, et le panneau s'ouvre quand vous exécutez le script. Exécutez un échéancier de prêt comme celui de la section 1.31, et une liste de sept soldes se pose à côté d'une seule ligne :

```epher
// a 1,000 loan at 1% a month over a year: the balance after each payment
for k in 0 to 6 do amort(1000, 0.01, 12, k)
```

```text
{1000, 921.151211322, 841.513934757, 761.080285426, 679.842299602, 597.791933919, 514.92106458}
```


L'exécution est une seule commande dans chaque éditeur :

| Éditeurs | Comment exécuter |
|---|---|
| VS Code, VSCodium, Cursor | **Run script** au-dessus de la première ligne (l'icône de lecture), **Ctrl+Entrée** (**Cmd+Entrée** sur macOS), **F5**, ou la palette de commandes |
| IDE JetBrains, Visual Studio | Le menu **Tools**, puis **Run Epher Script** |
| Neovim, Vim | `:EpherRun` |
| Emacs, Sublime Text | `C-c C-c` dans Emacs ; **LSP-epher: Run Script** dans la palette de commandes de Sublime Text |
| Zed | La tâche `epher: run current file`, qui a besoin de la commande `epher` (chapitre 4) sur votre PATH |
| Eclipse | Pas encore de commande d'exécution ; les réponses à côté des lignes fonctionnent quand même |

Le panneau montre la transcription comme le panneau de résultats de la calculatrice la montre (chapitre 2.2) : les lignes de préparation atténuées, la réponse mise en évidence, les matrices en grilles, et chaque erreur sur la ligne qui l'a causée. Choisissez un résultat pour sauter à sa ligne. Chaque graphique que le script dessine est dessiné dans le panneau comme une image : courbes, surfaces 3D, graphiques de données et le système solaire. Dans VS Code, les IDE JetBrains et Visual Studio, les graphiques sont dessinés dans le panneau ; dans Neovim, Vim, Emacs et Sublime Text, chaque graphique est écrit comme fichier SVG et ouvert avec la visionneuse d'images de votre système.

F5 dans VS Code n'est qu'une autre façon d'exécuter : epher n'a rien à mettre en pause ni à parcourir pas à pas, donc il n'y a pas de points d'arrêt.

### 6.5 Blocs de code epher dans les notes markdown

Markdown est le format de texte brut des fichiers README, des wikis et des applications de notes comme Obsidian : un fichier `.md`. En markdown, vous marquez un bloc comme code avec une *barrière* (fence), trois accents graves sur leur propre ligne avant et après, et le mot après la première barrière nomme le langage. Un *bloc de code epher* est une barrière dont le mot est `epher`, et dans l'éditeur il reçoit tout ce que reçoit un fichier `.epher`, au sein de la note :

````markdown
# A note on circles

The area of a circle of radius 3:

```epher
pi * 3 ^ 2
```
````


Le bloc est coloré comme du epher, une erreur est soulignée à son token, et `= 28.2743338823` apparaît à la fin de la ligne.

**Tous les blocs de code epher d'un fichier sont un seul script.** epher les lit dans l'ordre depuis le haut, comme si la prose n'y était pas. Un bloc plus loin peut donc utiliser un nom qu'un bloc plus tôt a défini, et c'est ainsi qu'une note s'écoule :

````markdown
```epher
radius = 5
```

The circumference is two pi times the radius:

```epher
2 * pi * radius
```
````


Le premier bloc montre `= 5` et le second `= 31.4159265359`.

**Exécuter une note.** Exécutez le fichier comme vous exécutez un script (section précédente). Chaque bloc s'exécute, dans l'ordre, et le panneau de résultats liste chaque réponse avec la ligne de la note d'où elle vient, donc une erreur pointe vers la ligne qui l'a causée.

Les blocs de code epher fonctionnent dès que vous ouvrez le fichier dans VS Code, VSCodium, Cursor, les IDE JetBrains, Visual Studio, Neovim et Eclipse. Dans Vim, Sublime Text et Emacs, vous activez d'abord markdown (une ligne ; la page IDE le montre). Zed ne peut pas attacher le langage aux fichiers markdown, donc là, les blocs restent des blocs de code ordinaires.

**Obsidian.** L'application de notes Obsidian a son propre plugin epher, et il n'a besoin d'aucune commande d'exécution. En vue lecture, chaque bloc de code epher montre ses valeurs à côté de ses instructions et dessine ses graphiques sous la ligne qui les a produits, et une erreur pointe vers sa ligne. Ça fonctionne aussi sur téléphones et tablettes, parce que le moteur est dans le plugin. Installez-le depuis les plugins communautaires d'Obsidian : cherchez epher.

### 6.6 Ce que l'éditeur ne fait pas

- **Il ne voit pas votre travail enregistré.** Chaque fichier, et chaque note, part d'une feuille propre : les fonctions, constantes et scripts que vous avez enregistrés dans la calculatrice (chapitres 3 à 5) ne sont pas disponibles dans l'éditeur. Et rien ne va dans l'autre sens : `save`, `save script`, `language` et `theme` tapés dans un fichier sont ignorés sans message, et une exécution n'est pas ajoutée à l'historique de la calculatrice. Tout ce dont un script a besoin, il doit le définir lui-même ; il s'exécute alors de la même façon dans l'éditeur, dans la calculatrice et depuis la ligne de commande.
- **Il ne parcourt pas un script pas à pas.** Il n'y a pas de points d'arrêt, parce qu'il n'y a rien à mettre en pause.
- **Une note s'exécute en entier.** Il n'y a pas moyen d'exécuter un seul bloc de code, et `epher note.md` n'exécute pas les blocs depuis la ligne de commande.
- **Zed n'a pas de fonctions markdown.** Les blocs de code epher d'une note y sont des blocs de code ordinaires, et exécuter un fichier `.epher` utilise la commande `epher`, dont la tâche d'exécution de Zed a besoin sur votre PATH.

## 7. Vos données et la vie privée

- Le **programme epher installé** (application de bureau, CLI et TUI)
  stocke fonctions, scripts, historique et choix de langue localement dans
  `~/.epher` (ou `EPHER_STORE_DIR`). Rien ne quitte votre ordinateur.
- L'**application web** ne stocke rien sur le disque : l'historique ne dure
  que tant que la page est ouverte. L'application web peut fonctionner hors
  ligne parce que c'est votre navigateur qui stocke la page elle-même.
- L'**extension d'éditeur et le plugin Obsidian** calculent sur votre appareil
  et n'envoient rien. Les IDE JetBrains, Sublime Text et Zed téléchargent le
  serveur de langage depuis les versions de epher sur GitHub une fois, à la
  première ouverture d'un fichier epher ; après, tout est local. Les autres
  portent le moteur dans l'extension, ou utilisent le serveur que vous avez
  installé vous-même.

Les six versions exécutent le calcul entièrement sur votre appareil.
Rien n'est envoyé nulle part.

