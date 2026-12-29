# epher-Benutzerhandbuch

Willkommen! epher ist ein programmierbarer, skriptfähiger Taschenrechner. Die
Sprache, die er ausführt, heißt ebenfalls epher, und sie ist überall
dieselbe: im Taschenrechner, auf der Befehlszeile, in deinem Code-Editor und
in einer Markdown-Notiz. Du kannst ihn für eine schnelle Berechnung nutzen
oder eigene Funktionen und kleine Programme aufbauen. Alles ist in acht
Sprachen verfügbar.

Dieses Handbuch richtet sich an komplette Einsteiger. Es beginnt mit der
einfachsten möglichen Berechnung und steigert sich bis zur vollen Kraft der
Sprache. Jedes Beispiel zeigt, was du eintippst und was epher antwortet.

Es gibt sechs Arten, epher zu nutzen. Wähle, was zu dir passt:

| Version | Was es ist | Am besten, wenn |
|---|---|---|
| **Befehlszeile** (CLI) | Textbefehle in einem Terminal | Du lebst im Terminal und magst Skripte |
| **REPL** | Eine interaktive `epher`-Sitzung am Prompt `epher>` | Du willst schnelles Hin und Her, ohne das Terminal zu verlassen |
| **Terminal-Oberfläche** (TUI) | Ein Vollbild-Programm im Terminal | Du willst eine Terminal-App mit Graphen und Verlauf auf dem Bildschirm |
| **Desktop-App** | Ein normales Desktop-Programm mit eigenem Fenster | Du willst eine normale Anwendung |
| **Web-App** (PWA) | Läuft in deinem Browser, installierbar, funktioniert offline | Du willst den schnellsten Start; keine Installation |
| **Editor** | Die epher-Erweiterung in deinem Code-Editor oder deiner Notiz-App: die Sprache, live beim Tippen | Du schreibst Skripte als Dateien oder hältst Rechnungen in Markdown-Notizen fest |

Die Desktop-App, die Befehlszeile, das REPL und die Terminal-Oberfläche
sind ein Programm: Ein einziger Download installiert den Befehl `epher`,
der alle vier kann. Die Web-App ist die Ausnahme: Sie braucht überhaupt
keinen Download. Der Editor ist die andere Ausnahme: Die epher-Erweiterung
bringt ihre eigene Kopie der Sprache mit, du musst den Taschenrechner also
nicht installieren.

Alle sechs Versionen verstehen genau dieselbe Sprache. Lerne sie einmal,
nutze sie überall.

## 1. Die Sprache epher

Dieses Kapitel lehrt die Sprache, die alle Versionen von epher teilen. In
der Web-App oder der Desktop-App gibst du einen Ausdruck ein und drückst
**Enter** (oder klickst auf den Button **=**). In der CLI startest du die
Sitzung mit `epher repl` und tippst nach dem Prompt `epher>`. In der TUI
(`epher tui`) tippst du einfach und drückst **Enter**. In der CLI kannst du
auch `epher "expression"` schreiben, um einen Ausdruck direkt auszuwerten. Im
Editor tippst du ihn in eine `.epher`-Datei und die Antwort erscheint neben der
Zeile (Kapitel 6).

### 1.1 Deine erste Berechnung

Tippe dies:

```epher
2 + 3 * 4
```

epher antwortet:

```text
14
```

Die Multiplikation wird vor der Addition ausgeführt, genau wie in der
Mathematik. Diese Regel heißt *Operatorrangfolge*.

### 1.2 Reihenfolge der Operationen

Die vollständige Rangfolge, von der stärksten zur schwächsten:

1. `!` Fakultät und `%` Prozent (beide nachgestellt)
2. `^` Potenz
3. `*` und `/` Multiplikation und Division
4. `+` und `-` Addition und Subtraktion

Nutze Klammern, um die Reihenfolge zu ändern:

```epher
(2 + 3) * 4
```

```text
20
```

Der Operator `^` berechnet Potenzen und arbeitet von rechts nach links:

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

(`2 ^ 3 ^ 2` bedeutet `2 ^ (3 ^ 2)`, also `2 ^ 9` = 512.)

Potenzen können gebrochen sein. `2 ^ 0.5` ist die Quadratwurzel aus 2:

```epher
2 ^ 0.5
```

```text
1.41421356237
```

Subtraktion und Division arbeiten von links nach rechts:

```epher
10 - 3 - 2
```

```text
5
```

Das Zeichen `%` ist ein nachgestellter Operator und bedeutet „durch 100 geteilt“: `5%` ist 0.05. Es schaut sich die Operatoren darum herum nie an, darum ist `200 + 10%` gleich 200.1. Um 200 um 10% zu erhöhen, schreib die Multiplikation aus:

```epher
200 * (1 + 10%)
```

```text
220
```


### 1.3 Die besonderen Zahlen pi, e, tau und phi

Die berühmten Konstanten sind eingebaut:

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

Zwei weitere: `tau` ist eine volle Umdrehung (2 pi), und `phi` ist der
Goldene Schnitt:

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

### 1.4 Vergleichen und Logik

Du kannst Zahlen vergleichen. Das Ergebnis ist entweder `true` oder
`false`:

| Vergleich | Bedeutung |
|---|---|
| `a > b` | a ist größer als b |
| `a < b` | a ist kleiner als b |
| `a >= b` | a ist größer oder gleich b |
| `a <= b` | a ist kleiner oder gleich b |
| `a == b` | a ist gleich b (beachte das doppelte `=`) |
| `a != b` | a ist ungleich b |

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

Kombiniere Vergleiche mit `and`, `or` und `not`:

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

### 1.5 Variablen

Gib einem Wert mit einem einzelnen `=` einen Namen:

```epher
x = 5
```

```text
5
```

epher gibt dir den Wert zurück. Ab jetzt kann `x` überall verwendet
werden:

```epher
x ^ 2
```

```text
25
```

Du kannst eine Variable jederzeit ändern. Sie behält ihren Wert, bis du
sie änderst:

```epher
x = x + 1
```

```text
6
```

> Namen dürfen Buchstaben und Unterstriche enthalten, wie `radius` oder
> `my_total`. Sie dürfen keine Leerzeichen enthalten und nicht mit einer Zahl beginnen.

Drei Namen sind reserviert: `i`, `j` und `k`, die imaginäre Einheit und die beiden Quaternionseinheiten (Abschnitte 1.18 und 1.30).

Die besondere Variable `ans` enthält immer die vorherige Antwort, wie
die `Ans`-Taste eines Taschenrechners, praktisch für Kettenrechnungen:

```epher
2 + 3
ans * 2
```

```text
5
10
```

Eine Liste kann auf einmal mehrere Namen füllen, `{a, b} = list` nimmt
eine Liste auseinander, von links nach rechts (Abschnitt 1.11 zeigt
Funktionen, die so mehr als eine Antwort zurückgeben):

```epher
{a, b} = {10, 20}; a + b
```

```text
{10, 20}
30
```

Eine Position, die du nicht willst, schreibst du als `_`:

```epher
{x, _} = {7, 8}; x
```

```text
{7, 8}
7
```

### 1.6 Konstanten: Namen, die sich nie ändern

Eine *Konstante* ist ein Name für einen Wert, der sich nie ändert, wie
das eingebaute `pi`, aber von dir gewählt. Definiere eine mit `const`:

```epher
const tax = 0.2
```
Das Definieren einer Konstante gibt nichts aus – eine Konstante ist eine Einstellung wie ein `def`, keine Antwort; die Bindung besteht dennoch.

Verwende sie überall dort, wo eine Zahl stehen kann:

```epher
100 * (1 + tax)
```

```text
120
```

Der Wert ist fest: ihn mit `=` zu ändern ist ein Fehler,

```epher
tax = 0.25
```

```text
error: cannot assign to constant tax
```

und dasselbe gilt, wenn du sie mit einem anderen Wert neu definierst:

```epher
const tax = 0.25
```

```text
error: constant already defined: tax
```

Konstanten unterscheiden sich von Variablen noch in einer weiteren
Hinsicht: Wie `pi` funktionieren sie innerhalb deiner eigenen Funktionen.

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

Speichere eine Konstante für künftige Sitzungen mit `save tax`, genau wie
eine Funktion (Kapitel 4.4).

> Eine Variable und eine Konstante können nicht denselben Namen haben:
> nach `const tax = 0.2` ist `tax = ...` immer ein Fehler. Wähle einen
> frischen Namen oder starte eine neue Sitzung.

### 1.7 Zeichenketten und print

Eine Zeichenkette ist Text in doppelten Anführungszeichen: `"hello"`. Zeichenketten hängen mit `+` aneinander, vergleichen mit `==` und `!=`, ordnen mit `<` und `>` (Wörterbuchreihenfolge), zählen mit `len` und indizieren 1-basiert wie Listen:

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

Ein Backslash in einer Zeichenkette beginnt eine **Escape-Folge**: `\n`
ist eine neue Zeile, `\t` ein Tabulator, und `\\` und `\"` sind der
Backslash und das Anführungszeichen selbst, so kann eine Zeichenkette
ein doppeltes Anführungszeichen enthalten:

```epher
s = "say \"hi\""
len("a\nb")
```

```text
say "hi"
3
```

**str(x)** schreibt einen Wert so, wie es das Antwortfeld täte, und
**print(a, b, …)** verbindet seine Argumente mit Leerzeichen zu einer
Zeile:

```epher
print("x =", 42)
```

```text
x = 42
```

Eine kleine Bibliothek deckt den Rest beim Schreiben von Berichten ab.
**upper** und **lower** ändern Groß- und Kleinschreibung, **trim**
entfernt Leerzeichen an den Enden, **substr** nimmt ein Stück heraus
(1-basiert wie jeder Index), **find** meldet, wo ein Text vorkommt (0,
wenn er fehlt), **replace** tauscht jedes Vorkommen eines Texts gegen
einen anderen, **split** zerbricht einen Text an einem Trennzeichen in
eine Liste, **join** klebt eine Liste zu einem Text zusammen, und
**fixed** schreibt eine Zahl mit genau so vielen Dezimalstellen, wie du
verlangst, die Null, die ein Bericht will, bleibt erhalten:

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

### 1.8 Entscheidungen mit if

`if` wählt zwischen zwei Werten:

```epher
if 3 > 2 then 10 else 20
```

```text
10
```

Die Form ist immer `if condition then value_if_true else value_if_false`.
Der `else`-Teil ist Pflicht.

Ein nützlicheres Beispiel mit einer Variablen:

```epher
price = 100
if price > 50 then 2 else 1
```

```text
100
2
```

> Ein `if` kann jetzt auch Zeichenketten vergleichen (Abschnitt 1.7): beide
> Zweige müssen nur Werte derselben Art sein: Zahlen mit Zahlen,
> Zeichenketten mit Zeichenketten.

### 1.9 Schleifen mit while

`while` wiederholt eine Anweisung, solange eine Bedingung gilt:

```epher
x = 0; while x < 5 do x = x + 1; x
```

```text
0
5
```

Lies das Skript so: *starte x bei 0; solange x kleiner als 5 ist, addiere 1
zu x; zeige dann x.* Das Ergebnis ist 5, weil die Schleife fünfmal lief.

> **Sicherheitsnetz:** epher stoppt jede Schleife nach 100.000 Schritten und zeigt
> `error: step limit exceeded`. Das schützt dich vor Schleifen, die nie
> enden würden. Wenn du das siehst, ist deine Bedingung vermutlich nie falsch geworden.

Eine Schleife lässt sich auch absichtlich verlassen: der nächste
Abschnitt führt `break` und `continue` ein, und eine Funktion `return`
(Abschnitt 1.11).

### 1.10 Schleifen mit for

`for` wiederholt eine Anweisung einmal pro Wert und sammelt die Werte des Körpers in einer Liste: über einen Bereich `start to end` (einschließlich) mit optionalem `step` oder über die Elemente einer Liste:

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

Die Schleifenvariable gilt nur innerhalb der Schleife: Danach bedeutet der Name wieder wie zuvor, während Zuweisungen an andere Namen im Schleifenkörper erhalten bleiben. Mit print schreibt eine Schleife lesbare Zeilen:

```epher
for k in 1 to 3 do print("line", k)
```

```text
{line 1, line 2, line 3}
```

Derselbe Sicherheitsschalter von 100.000 Schritten begrenzt eine for-Schleife wie eine while-Schleife.

**Eine Schleife vorzeitig verlassen.** `break` stoppt die Schleife auf
der Stelle; die bis dahin gesammelten Werte sind die Antwort der
Schleife. `continue` überspringt den Rest des Durchlaufs und geht zum
nächsten Wert. Beide sind Anweisungen, sie stehen also hinter einem
`if`:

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

Den mittleren lies so: für k von 1 bis 10, wenn k gleich 4 ist, stopp;
sonst gib k zurück. Die Antwort der Schleife sind die Werte, die sie
vor dem Stoppen gesehen hat. Das letzte Paar zeigt `continue` beim
Zählen: die gesammelte Liste der for-Zeile ist die laufende Summe - 1,
dann 4, dann 9 - und die geraden Durchläufe wurden übersprungen, also
trugen sie nichts bei. Das abschließende `total`, 9, ist die Summe der
ungeraden Werte. Ein `if` ohne `else` trägt nichts bei, wenn seine
Bedingung falsch ist, so behält die erste Schleife nur die ungeraden
Werte, und so kann eine Schleife eine Liste *filtern* wie auch
umformen.


### 1.11 Eigene Funktionen mit def

Eine Funktion ist eine Berechnung mit einem Namen und Parametern:

```epher
def f(x) = x ^ 2
```

Dann verwende sie:

```epher
f(7)
```

```text
49
```

Funktionen können mehrere Parameter annehmen:

```epher
def area(w, h) = w * h
area(3, 4)
```

```text
12
```

Du kannst auch eine Funktion ohne Parameter definieren:

```epher
def answer() = 42
answer()
```

```text
42
```

**Ein Körper mit mehreren Schritten.** Wenn ein Ausdruck nicht reicht,
gib der Funktion einen `do … end`-Körper. Die Anweisungen laufen der
Reihe nach ab, und der Wert der letzten ist die Antwort:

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

Der Zwischenname `c` lebt innerhalb des Aufrufs; er ist nach außen
nicht sichtbar, und zwei Aufrufe sehen gegenseitig ihr `c` nicht.

**return: Antwort sofort.** `return value` antwortet sofort und
überspringt den Rest des Körpers, die natürliche Form für eine Wahl
mit frühzeitigem Ausstieg:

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

`return` verlässt auch eine Schleife, die sucht, in dem Moment, in dem
sie findet:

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

Eine Regel hält die Blöcke lesbar: das `end` schließt immer das do der
Funktion, ein `if`, `for` oder `while` bekommt kein `end`. Ein Körper,
der ohne Antwort endet (etwa weil jeder Pfad nichts zurückgab), ist ein
Fehler, keine Stille: epher sagt es und nennt die Funktion.

> **Mehr als eine Antwort?** Gib eine Liste zurück, und benenne sie in
> einem Zug mit dem Destrukturieren aus Abschnitt 1.5:
> `{mean, sd} = {4, 1.6}`.

### 1.12 Rekursion: eine Funktion, die sich selbst aufruft

Das berühmteste Beispiel sind die Fibonacci-Zahlen:

```epher
def fib(n) = if n <= 1 then n else fib(n - 1) + fib(n - 2)
```

```epher
fib(10)
```

```text
55
```

`fib(10)` ist die 10. Fibonacci-Zahl. Die Funktion ruft sich selbst mit
kleineren Argumenten auf, bis sie `n <= 1` erreicht. Das funktioniert,
weil die Form `if ... then ... else ...` nur den Zweig berechnet, den sie
braucht.

> Der Körper einer Funktion ist ein Ausdruck nach dem `=`, oder ein
> `do … end`-Block aus mehreren Anweisungen mit `return` für frühe
> Ausstiege (Abschnitt 1.11). Kombiniere mehrere Berechnungen
> stattdessen in einem Skript (nächster Abschnitt), wenn keine
> Funktion nötig ist.

### 1.13 Skripte: mehrere Anweisungen auf einmal

Ein *Skript* sind mehrere Anweisungen, verbunden mit `;` oder mit
Zeilenumbrüchen, die genau dasselbe bedeuten. Sie werden nacheinander
ausgeführt:

```epher
x = 10; y = x + 5; x + y
```

```text
10
15
25
```

Mit Skripten baust du kleine Programme: Variablen einrichten, Schleifen
laufen lassen und ein Endergebnis zeigen.

Ein Skript ist auch **in sich abgeschlossen**: die Konstanten und
Funktionen, die es definiert, sind seine eigenen und werden vergessen,
wenn das Skript endet; seine Variablen und `ans` bleiben. Genau darum
kannst du Beispiel um Beispiel laufen lassen: Ein Skript, das mit
`const tax = 0.25` beginnt, läuft beim zehnten Mal genau so wie beim
ersten, egal was frühere Skripte definiert haben. Soll eine Konstante
oder Funktion eines Skripts in der Sitzung bleiben, ende mit `share`:

```epher
const tax = 0.2
total = 100 * (1 + tax)
share tax        # the session keeps tax; total stays with the script
```

Zeilenumbrüche und `;` sind dasselbe Trennzeichen, und du kannst sie frei
mischen. Der Button **Kopieren** über einem mehrzeiligen Beispiel kopiert
das ganze Skript, und du kannst es direkt in epher einfügen: das
Eingabefeld in der Web-App und in der Desktop-App, die
Terminal-Oberfläche und `epher repl` führen alle jede Zeile der Reihe
nach aus, genau so, als hättest du sie eine nach der anderen getippt.
Mehrere Anweisungen mit `;` in einer Zeile zu verbinden, funktioniert
ebenfalls überall, auch in der Einmal-Befehlszeile (Abschnitt 4.1).

Ein Skript kann auch in einer Datei mit dem Dateityp `.epher` leben: Die
Editor-Erweiterung führt es live aus, jede Antwort neben ihrer Zeile (Kapitel
6), und die Befehlszeile führt es nach Namen aus (Abschnitt 4.2).


Skripte können **Kommentare** tragen - Notizen für dich, die epher überspringt, geschrieben wie in PHP. `//` oder `#` kommentiert bis zum Zeilenende, und `/* ... */` kommentiert einen Block aus. Eine Notiz zu einer Anweisung steht an deren Ende, hinter `//`, niemals innerhalb der Anweisung:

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
### 1.14 Exakte Ergebnisse: frac, dec und big

Normalerweise rechnet epher mit Dezimalzahlen wie ein
Taschenrechner, und Ergebnisse werden wie auf einem Taschenrechner
auf zwölf signifikante Stellen gerundet: `0.1 + 0.2` ist `0.3`, nie
`0.30000000000000004`. Exakte Brüche sind standardmäßig
eingeschaltet, ein Ergebnis mit einem guten Bruch mit kleinem
Nenner, dessen Dezimaldarstellung sich wiederholt, wird als solcher
angezeigt. `1 / 3` zeigt sich ohne Nachfrage als `1/3`:

```epher
1 / 3
```

```text
1/3
```

Bei **exakten Brüchen aus** in den Ergebnis-Einstellungen (Kapitel 2.2)
zeigt dieselbe Division `0.333333333333`. **frac(n, d)** erzeugt
einen exakten Bruch, der bei Berechnungen exakt bleibt:

```epher
frac(1, 3)
```

```text
1/3
```

Brüche bleiben bei Berechnungen exakt:

```epher
frac(1, 3) * 3
```

```text
1
```

**dec(x)** erzeugt eine exakte Dezimalzahl. `0.1 + 0.2` zeigt in
beiden Fällen `0.3`, der Unterschied liegt in der Arithmetik:

```epher
0.1 * 3 - 0.3
dec(0.1) * 3 - dec(0.3)
```

```text
0.0000000000000000555111512313
0.0
```

Das Gleitkomma-Ergebnis trägt den winzigen Rundungsfehler, den jeder
Computer bei Dezimalzahlen macht; `dec()` hält die Rechnung exakt.

**big(x)** erzeugt eine exakte ganze Zahl, für Werte, die zu groß für
einen Taschenrechner sind:

```epher
big(10 ^ 20)
```

```text
100000000000000000000
```

**Zahlensysteme** schreiben ganze Zahlen so, wie die Fachwelt sie notiert:
`0b` für binär, `0o` für oktal, `0x` für hexadezimal (das Präfix ändert
nur die Schreibweise, nie den Wert):

```epher
0b1010 + 0xFF
```

```text
265
```

Zurück geht es mit **bin(x)**, **oct(x)** und **hex(x)**. Sie liefern die
präfixbehaftete Schreibweise einer ganzen Zahl, direkt wieder einsetzbar:

```epher
hex(255)
bin(10)
```

```text
0xff
0b1010
```

**exact(x)** rekonstruiert den exakten Bruch hinter einem Dezimalergebnis: jeder Wert mit einem guten Bruch mit kleinem Nenner wird als solcher angezeigt. Dieselbe Rekonstruktion steckt hinter der Standardanzeige der Apps, daher erscheint `1 / 3` meist direkt als `1/3`:

```epher
exact(0.3333333333333333)
exact(0.30000000000000004)
```

```text
1/3
3/10
```

Ein irrationaler Wert wie `pi` hat keinen guten Bruch, `exact()` lässt ihn daher unverändert.

Die Anzeigebefehle schreiben eine Zahl in anderer Notation. **scientific(x)** nutzt eine Ziffer vor dem Exponenten, **engineering(x)** Exponenten in Dreierschritten (die Mantisse bleibt zwischen 1 und 1000), und **grouped(x)** setzt dünne Leerzeichen als Tausendertrenner:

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

Auch die Web-App und das TUI bieten diese als Anzeigeoptionen an (siehe Kapitel 2.2 und 5.2): exakte Brüche an/aus, Auto-/wissenschaftliche/technische Notation und Tausendertrenner. Die Optionen ändern nur die Darstellung; die Werte bleiben darunter gewöhnliche Dezimalzahlen.

### 1.15 Eingebaute Funktionen

epher hat die Funktionen eines wissenschaftlichen Taschenrechners, nach
Familien gruppiert.

Trigonometrie arbeitet in Bogenmaß (Radiant). Nutze `deg` und `rad` zum
Umrechnen:

| Funktion | Bedeutung | Beispiel | Ergebnis |
|---|---|---|---|
| `sin(x)`, `cos(x)`, `tan(x)` | trigonometrische Funktionen | `sin(pi / 2)` | `1` |
| `asin(x)`, `acos(x)`, `atan(x)` | inverse trigonometrische Funktionen | `atan(1)` | `0.7853981633974483` |
| `atan2(y, x)` | Winkel des Punkts (x, y) | `atan2(1, 1)` | `0.7853981633974483` |
| `deg(x)` | Bogenmaß → Grad | `deg(pi)` | `180` |
| `rad(x)` | Grad → Bogenmaß | `rad(180)` | `3.14159265359` |
| `sinh(x)`, `cosh(x)`, `tanh(x)` | hyperbolische Funktionen | `sinh(1)` | `1.1752011936438014` |
| `asinh(x)`, `acosh(x)`, `atanh(x)` | inverse hyperbolische Funktionen | `acosh(1)` | `0` |

Potenzen, Wurzeln und Logarithmen (auf einem Taschenrechner ist `log` die
Basis 10):

| Funktion | Bedeutung | Beispiel | Ergebnis |
|---|---|---|---|
| `sqrt(x)` | Quadratwurzel | `sqrt(16)` | `4` |
| `cbrt(x)` | Kubikwurzel | `cbrt(-27)` | `-3` |
| `root(n, x)` | n-te Wurzel | `root(3, 8)` | `2` |
| `exp(x)` | e hoch x | `exp(1)` | `2.71828182846` |
| `ln(x)` | natürlicher Logarithmus | `ln(e)` | `1` |
| `log(x)` | Logarithmus zur Basis 10 | `log(100)` | `2` |
| `log2(x)` | Logarithmus zur Basis 2 | `log2(8)` | `3` |
| `logb(b, x)` | Logarithmus zur Basis b | `logb(2, 8)` | `3` |
| `hypot(a, b)` | Hypotenuse | `hypot(3, 4)` | `5` |
| `5!` (auch `fact(n)`) | Fakultät | `5!` | `120` |

Runden, Vorzeichen und ganze Zahlen:

| Funktion | Bedeutung | Beispiel | Ergebnis |
|---|---|---|---|
| `abs(x)` | Betrag | `abs(-3)` | `3` |
| `floor(x)` / `ceil(x)` | abrunden / aufrunden | `floor(2.7)` | `2` |
| `round(x)` | nächstgelegene, ab halb von null weg | `round(2.5)` | `3` |
| `trunc(x)` | Nachkommastellen abschneiden | `trunc(-2.9)` | `-2` |
| `sign(x)` | -1, 0 oder 1 | `sign(-5)` | `-1` |
| `ncr(n, r)` | Kombinationen | `ncr(52, 5)` | `2598960` |
| `npr(n, r)` | Permutationen | `npr(5, 2)` | `20` |
| `gcd(a, b)` / `lcm(a, b)` | gemeinsame Teiler und Vielfache | `gcd(12, 18)` | `6` |
| `mod(a, b)` | Rest | `mod(7, 3)` | `1` |

Primzahlen und Teiler arbeiten mit ganzen Zahlen:

| Funktion | Bedeutung | Beispiel | Ergebnis |
|---|---|---|---|
| `isprime(n)` | wahr, wenn n eine Primzahl ist | `isprime(97)` | `true` |
| `nextprime(n)` / `prevprime(n)` | die nächsten Primzahlen | `nextprime(10)` | `11` |
| `factors(n)` | Primfaktorzerlegung | `factors(360)` | `2^3 * 3^2 * 5` |
| `totient(n)` | Eulersche Phi-Funktion | `totient(12)` | `4` |
| `ndivisors(n)` | Anzahl der Teiler | `ndivisors(360)` | `24` |
| `modpow(b, e, m)` | b hoch e, modulo m, exakt | `modpow(2, 10, 1000)` | `24` |


Statistik nimmt beliebig viele Argumente:

| Funktion | Bedeutung | Beispiel | Ergebnis |
|---|---|---|---|
| `sum(...)` / `product(...)` | Summen und Produkte | `sum(1, 2, 3)` | `6` |
| `mean(...)` | Mittelwert | `mean(1, 2, 3)` | `2` |
| `median(...)` | mittlerer Wert | `median(1, 2, 3, 4)` | `2.5` |
| `min(...)` / `max(...)` | kleinster / größter Wert | `max(4, 1, 3)` | `4` |
| `variance(...)` / `stdev(...)` | Streuung der Werte | `stdev(2, 4)` | `1` |

Die exakten Ebenen aus Abschnitt 1.14 bleiben:

| Funktion | Bedeutung | Beispiel | Ergebnis |
|---|---|---|---|
| `frac(n, d)` | exakter Bruch | `frac(1, 3)` | `1/3` |
| `dec(x)` | exakte Dezimalzahl | `dec(0.1)` | `0.1` |
| `big(x)` | exakte ganze Zahl | `big(10 ^ 20)` | `100000000000000000000` |
| Binär, oktal, hexadezimal | `0b…`, `0o…`, `0x…` | `0xFF + 0b1` |
| Basisschreibweise | `bin(x)`, `oct(x)`, `hex(x)` | `hex(255)` |
| Primzahlen | `isprime(n)`, `factors(n)`, … | `factors(360)` |
| `bin(x)` / `oct(x)` / `hex(x)` | Schreibweise mit Präfix in Basis 2 / 8 / 16 | `hex(255)` | `0xff` |

Sie lassen sich wie alles andere kombinieren:

```epher
min(sqrt(16), 5)
```

```text
4
```

Die physikalischen Konstanten verwenden SI-Einheiten, wie die astronomischen in Abschnitt 1.29:

| Name | Bedeutung | Wert |
|---|---|---|
| `G` | Newtons Gravitationskonstante | 6.6743e-11 |
| `gamma` | Euler-Mascheroni-Konstante | 0.577215664902 |
| `q_e` | Elementarladung | 1.602176634e-19 |
| `ev` | Elektronenvolt in Joule | 1.602176634e-19 |
| `eps_0` | Permittivität des Vakuums | 8.8541878128e-12 |
| `mu_0` | Permeabilität des Vakuums | 1.25663706212e-6 |
| `z_0` | Wellenwiderstand des Vakuums | 376.730313668 |
| `m_e` | Masse des Elektrons | 9.1093837139e-31 |
| `m_p` | Masse des Protons | 1.67262192595e-27 |
| `m_n` | Masse des Neutrons | 1.67492750056e-27 |
| `m_u` | Atomare Masseneinheit | 1.66053906892e-27 |
| `a_0` | Bohrscher Radius | 5.29177210544e-11 |
| `alpha` | Feinstrukturkonstante | 0.0072973525643 |
| `r_inf` | Rydberg-Konstante | 10973731.568160 |
| `mu_b` | Bohrsches Magneton | 9.2740100783e-24 |
| `n_a` | Avogadro-Konstante | 6.02214076e23 |
| `faraday` | Faraday-Konstante, C/mol | 96485.33212 |
| `r_gas` | Universelle Gaskonstante | 8.31446261815 |
| `atm` | Standardatmosphäre in Pascal | 101325 |
| `wien` | Wiensche Wellenlängenkonstante | 0.002897771955 |
| `phi_0` | Magnetisches Flussquantum | 2.067833848e-15 |
| `m_P` | Planck-Masse | 2.176434e-8 |
| `l_P` | Planck-Länge | 1.616255e-35 |
| `t_P` | Planck-Zeit | 5.391247e-44 |
| `r_e` | klassischer Elektronenradius | 2.8179403205e-15 |
| `lambda_c` | Compton-Wellenlänge | 2.42631023867e-12 |
| `mu_n` | Kernmagneton | 5.050783699e-27 |


### 1.16 Fehler lesen

Wenn etwas schiefläuft, sagt es dir epher, statt zu raten:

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

Das letzte Beispiel ist wichtig: epher sagt dir genau, welchen Namen es
nicht kennt, damit du deinen Ausdruck korrigieren kannst.

### 1.17 Kurzreferenz

| Was | Syntax | Beispiel |
|---|---|---|
| Addieren, Subtrahieren, Multiplizieren, Dividieren | `+ - * /` | `7 / 2` |
| Potenz | `^` (von rechts nach links) | `2 ^ 10` |
| Fakultät | `!` (nachgestellt) | `5!` |
| Prozent | `%` (nachgestellt) | `200 * (1 + 10%)` |
| Klammern | `( )` | `(2 + 3) * 4` |
| Konstanten | `pi`, `e`, `tau`, `phi` | `2 * pi` |
| Wissenschaftliche Notation | `2.5e-3` | `6.02e23` |
| Vergleichen | `> < >= <= == !=` | `3 >= 2` |
| Logik | `and or not` | `a > 1 and a < 10` |
| Variable | `name = value` | `x = 5` |
| Konstante | `const name = value` | `const tax = 0.2` |
| Entscheidung | `if c then a else b` | `if x > 0 then 1 else -1` |
| Anweisungen wählen | `if c then Anweisung [else Anweisung]` | `if k == 4 then break` |
| Schleife | `while c do statement` | `while x < 5 do x = x + 1` |
| for-Schleife | `for k in a to b step s do Anweisung` | `for k in 1 to 5 do k^2` |
| Schleife verlassen / überspringen | `break`, `continue` | `if k == 4 then break` |
| Funktion | `def name(params) = expr` oder `do … end` | `def f(x) = x ^ 2` |
| Antwort sofort | `return value` | `if ok then return x` |
| Mehrere Namen | `{a, b} = list` (`_` überspringt) | `{m, sd} = stats(d)` |
| Zeichenketten | `"..."`, `+` fügt zusammen, `s[k]`, `==`, `<` | `"a" + "b"` |
| Zeichenketten-Bibliothek | `upper` `lower` `trim` `substr` `split` `join` `find` `replace` `fixed` | `split("a,b", ",")` |
| Print | `print(a, b, ...)` | `print("x =", 42)` |
| Skript | Anweisungen, verbunden mit `;` oder Zeilenumbrüchen | `x = 1; x + 1` |
| Exakter Bruch | `frac(n, d)` | `frac(1, 3)` |
| Exakte Dezimalzahl | `dec(x)` | `dec(0.1) + dec(0.2)` |
| Exakte ganze Zahl | `big(x)` | `big(10 ^ 20)` |
| Bruch rekonstruieren | `exact(x)` | `exact(0.3333333333333333)` |
| Wissenschaftlich, technisch, gruppiert | `scientific(x)` `engineering(x)` `grouped(x)` | `engineering(12345)` |
| Imaginäre Einheit | `i`, oder ein Literal `4i` | `sqrt(-1)` |
| Komplexe Teile | `re(z)` `im(z)` `arg(z)` `conj(z)` `abs(z)` | `re(3 + 4i)` |
| Gleichung lösen | `solve lhs == rhs` | `solve x^2 == 9` |
| Numerische Ableitung | `derivative(expr, x)` | `derivative(x^2, 3)` |
| Bestimmtes Integral | `integral(expr, a, b)` | `integral(x^2, 0, 3)` |
| Binär, oktal, hexadezimal | `0b…`, `0o…`, `0x…` | `0xFF + 0b1` |
| Basisschreibweise | `bin(x)`, `oct(x)`, `hex(x)` | `hex(255)` |
| Primzahlen | `isprime(n)`, `factors(n)`, … | `factors(360)` |
| Listenliteral | `{…}` | `{1, 2, 3}` |
| Listenelement | `list[k]` (ab 1) | `{5, 6}[2]` |
| Listenstatistik | `mean(liste)`, `median(liste)`, … | `stdev(d)` |
| Listenform | `len(s)`, `sort(s)`, `mode(s)`, `range(s)`, `quartile(s, k)` | `quartile(d, 1)` |
| Lineare Regression | `linreg(xs, ys)` | `linreg(x, y)` |
| Regressionsfamilie | `quadreg` `expreg` `powreg` `logreg` | `quadreg(xs, ys)` |
| Normalverteilung | `normpdf` `normcdf` `invnorm` | `invnorm(0.975)` |
| t-Verteilung | `tpdf` `tcdf` `invt` | `invt(0.975, 10)` |
| Chi-Quadrat | `chi2pdf` `chi2cdf` `invchi2` | `chi2cdf(3.84, 1)` |
| Diskrete Verteilungen | `binompdf` `binomcdf` `poissonpdf` `poissoncdf` | `binomcdf(2, 10, 0.5)` |
| Tests und Intervalle | `ztest` `ttest` `zinterval` `tinterval` `chisq_gof` | `tinterval(d, 0.95)` |
| ANOVA und gepaarter t | `anova(listen...)`, `ttestpaired(a, b)` | `anova(g1, g2, g3)` |
| Datenplots | `graph scatter(xs, ys)` `histogram(data)` `boxplot(data)` | `graph boxplot(d)` |
| Zufallszahlen | `random()`, `random(a, b)`, `randint(a, b)`, `randseed(n)` | `randint(1, 6)` |
| Normalverteilte Ziehungen | `randn(mu, sigma)` | `randn(0, 1)` |
| Konstanten-Browser | Hilfe → Konstanten: alle eingebauten Konstanten, nach Gruppe | Hilfe → Konstanten |
| Größe | `5 m`, `60 mile/hr`, `1 km` | `2 m^2` |
| Umrechnen | `expr in Einheit` oder `expr -> Einheit` | `72 km/hr in m/s` |
| Vorsätze | `k M G T m µ n p` skalieren jede Einheit | `5 km`, `3 MPa`, `1 GHz` |
| Bitweises Und, Oder | `a & b`, `a \| b` | `0xFF & 0x0F` |
| Bitweises exklusives Oder | `a xor b` | `5 xor 3` |
| Bitweises Nicht | `~a` | `~0` |
| Verschiebungen | `a << n`, `a >> n` | `1 << 8` |
| Wortbreite | `bits(n)` für 8, 16, 32, 64 | `bits(8)` |
| Implizite Beziehung | `graph lhs == rhs` | `graph x^2 + y^2 == 1` |
| Matrix-Literal | `[[1, 2], [3, 4]]` | `[[1, 2], [3, 4]] * [[5, 6], [7, 8]]` |
| Matrixfunktionen | `det` `inv` `transpose` `trace` `dim` `ref` `rref` | `rref([[2, 1, 5], [1, -1, 1]])` |
| TVM-Löser | `tvm_n` `tvm_i` `tvm_pv` `tvm_pmt` `tvm_fv` | `tvm_pmt(360, 0.08/12, -100000, 0)` |
| Kapitalwert und interner Zinsfuß | `npv(rate, flows)` `irr(flows)` | `irr({-100, 60, 60})` |
| Tilgung | `amort(p, r, n, k)` | `amort(1000, 0.01, 12, 6)` |
| Zinsen | `simple_interest` `compound_interest` | `compound_interest(1000, 0.05, 2)` |

### 1.18 Komplexe Zahlen

epher rechnet automatisch mit komplexen Zahlen. Die imaginäre Einheit ist **i**, genau wie `pi`:

```epher
i ^ 2
sqrt(-1)
```

```text
-1
i
```

Anders als jeder andere eingebaute Name kann `i` nicht wiederverwendet werden: `i = 5` wird abgelehnt, sodass die imaginäre Einheit nie verdeckt werden kann - weder durch eine Zuweisung noch durch eine alte gespeicherte Sitzung. `j` und `k`, die beiden anderen Quaternionseinheiten (Abschnitt 1.30), folgen derselben Regel.

Schreiben Sie eine komplexe Zahl mit dem `i`-Suffix, ohne Multiplikationszeichen: `3 + 4i` ist ein Literal, `2.5i` funktioniert, ebenso die Basisliterale (`0xFFi`). Die übliche Arithmetik erweitert sich: Addieren, Subtrahieren, Multiplizieren, Dividieren und Potenzen funktionieren, und `i` folgt der normalen Rangfolge (`i ^ 2` bindet wie jede Potenz).

Auch die reellen Funktionen erweitern sich. Mit einem komplexen Argument rechnen sie in der komplexen Ebene; mit einem reellen Argument außerhalb ihres reellen Definitionsbereichs liefern sie das Hauptwert-Ergebnis statt eines Fehlers:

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

(`exp(i * pi)` ist exakt `-1`; die letzten Ziffern sind das Rauschen von `sin(pi)` in der Arithmetik des Rechners.)

Vier Funktionen lesen die Teile einer komplexen Zahl, und `abs()` ist ihr Betrag:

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

Nur-ganzzahlige Funktionen (`fact`, `gcd`, `floor`, `isprime`, ...) weisen komplexe Argumente mit einem Typfehler zurück.

### 1.19 Gleichungen lösen

**solve** findet die Nullstellen einer Gleichung in einer Variablen. Die Gleichung verwendet `==`:

```epher
solve x^2 == 5*x + 6
```

```text
x = -1, x = 6
```

Polynomiale Gleichungen (aus `+ - * ^` und Konstanten) liefern jede Nullstelle, reell und komplex:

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

Die gesuchte Variable ist `x`, wenn sie vorkommt, sonst die einzige andere Variable. Konstanten und gebundene Variablen wirken als Parameter:

```epher
const kk = 3
solve kk*x == 12
```

```text
x = 4
```

Jede andere Gleichung wird numerisch über -100..100 abgetastet: Nullstellen werden über Vorzeichenwechsel eingeklammert, daher listet `solve sin(x) == 0.5` jede Nullstelle in diesem Bereich. Zwei ehrliche Einschränkungen: Eine Nullstelle, bei der die Funktion nur berührt (wie `x^2 == 0` über den numerischen Pfad), kann übersehen werden, und Gleichungen in mehreren ungebundenen Variablen sind ein Fehler.

### 1.20 Analysis: Ableitung und Integral

**derivative(expr, p)** ist die numerische Ableitung von `expr` an der Stelle `p`. Das erste Argument bleibt ein Ausdruck, und seine freie Variable ist die differenzierte:

```epher
derivative(x^2, 3)
derivative(sin(t), 0)
```

```text
6
1
```

Weil das Argument ein Ausdruck bleibt, ist die Ableitung grafisch darstellbar: `graph derivative(x^3 - x, x)` zeichnet die Steigungskurve.

**integral(expr, a, b)** ist das bestimmte Integral von `a` bis `b`, berechnet mit adaptiver Simpson-Quadratur:

```epher
integral(x^2, 0, 3)
integral(sin(x), 0, pi)
```

```text
9
2
```

`integral(x^2, 3, 0)` ist `-9` (das vorzeichenbehaftete Integral), und eine grafisch darstellbare obere Grenze funktioniert: `graph integral(x^2, 0, x)`.

Beide sind numerisch; die Ausdrücke müssen im Bereich reellwertig sein, und ein Ausdruck in mehreren Variablen ist ein Fehler.

### 1.21 Daten: Listen, Statistik und Regression

Eine Liste ist eine Zahlenreihe in geschweiften Klammern: `{1, 2, 3}`.
Die Elemente sind Ausdrücke, die leere Liste `{}` ist erlaubt, und eine
Liste wird wie jeder Wert an einen Namen gebunden:

```epher
d = {12, 15, 14, 16, 13, 15, 14, 17}
d[2]
len(d)
```

`list[k]` ist das k-te Element, 1-basiert wie ein Taschenrechner es
erwartet; ein Index außerhalb der Liste ist ein Fehler. Die Klammer
bindet enger als `^`, also ist `d[2]^2` gleich `(d[2])^2`.

Die Arithmetik über einer Liste ist elementweise; eine einzelne Zahl
wird auf jedes Element angewendet:

```epher
{1, 2, 3} * 2
{1, 2, 3} + 10
```

Zwei Listen müssen für `+ - * / ^` gleich lang sein. `==` und `!=`
vergleichen ganze Listen; Ordnungsvergleiche lehnen Listen ab.

Die Statistikfunktionen nehmen eine Liste als einziges Argument (die
Mehrfachargument-Form bleibt, `mean(1, 2, 3)` funktioniert weiter):
`sum product mean median mode variance stdev min max range`. Die
neuen Formfunktionen sind `len(liste)`, `sort(liste)` (aufsteigende
Kopie), `mode(liste)` (häufigster Wert, bei Gleichstand der kleinste),
`range(liste)` (größter minus kleinster Wert) und `quartile(liste, k)`
für k in 1..3 (Quartile nach TI-Art, Median der Hälften):

```epher
mean(d)
median(d)
quartile(d, 1)
```

**linreg(xs, ys)** passt die Ausgleichsgerade durch zwei gleich lange
Listen an und berichtet sie mit dem Korrelationskoeffizienten r:

```epher
linreg({1, 2, 3, 4}, {2.1, 4.2, 5.8, 8.1})
```

Die angepasste Gerade ist eine Anzeige wie die Lösungen von solve; das
Bild der Anpassung zeigt das Streudiagramm (Abschnitt 1.23).

Der Rest der Regressionsfamilie passt die Modelle an, in die Taschenrechner hineinwachsen: **quadreg** passt `y = a*x^2 + b*x + c` an (mindestens 3 Punkte), **expreg** passt `y = a*e^(b*x)` an (y > 0), **powreg** passt `y = a*x^b` an (x und y > 0), und **logreg** passt `y = a + b*ln(x)` an (x > 0). Jedes meldet das Modell mit seinem r:

```epher
quadreg({1, 2, 3, 4}, {1, 4.1, 8.9, 16.2})
expreg({1, 2, 3}, {2.7, 7.4, 20.1})
```

```text
y = 1.05*x^2 + -0.21*x + 0.2 (r = 0.9999)
y = 0.9911*e^(1.0037*x) (r = 1)
```

Das r eines transformierten Fits ist die Korrelation des linearisierten Paares: dieselbe Zahl, die TI und NumWorks melden. Jedes Modell kann sich auch über ein Streudiagramm legen: `graph scatter(xs, ys, quadreg)` (oder expreg, powreg, logreg) zeichnet die Punkte mit der Kurve dieses Modells.

### 1.22 Verteilungen und Hypothesentests

Die Wahrscheinlichkeitsfunktionen decken die Standardnormal-, die
t-, die Chi-Quadrat-, die Binomial- und die Poisson-Verteilung ab. Die
Normal-Familie nimmt ein oder drei Argumente, ein Argument ist die
Standardnormalverteilung:

```epher
normcdf(1.96)
invnorm(0.975)
normcdf(12, 10, 2)
```

`normpdf(x[, mu, sigma])`, `normcdf(x[, mu, sigma])`, `invnorm(p[,
mu, sigma])`; `tpdf(x, df)`, `tcdf(x, df)`, `invt(p, df)`;
`chi2pdf(x, df)`, `chi2cdf(x, df)`, `invchi2(p, df)`;
`binompdf(k, n, p)`, `binomcdf(k, n, p)`; `poissonpdf(k, lambda)`,
`poissoncdf(k, lambda)`. Die `inv*`-Funktionen beantworten die
umgekehrte Frage: `invt(0.975, 10)` ist der t-Wert, unter dem 97.5 %
der Masse liegt.

Die Tests nehmen eine Datenliste und melden die Prüfgröße und den
zweiseitigen p-Wert als Anzeigetext; die Intervalle melden
`(untere, obere)` auf dem von Ihnen genannten Niveau:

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

`ttest(daten, mu0)` und `tinterval(daten, niveau)` verwenden die
Stichproben-Standardabweichung (n−1); `ztest(daten, mu0, sigma)` und
`zinterval(daten, sigma, niveau)` benötigen das bekannte sigma.
`chisq_gof(beobachtet, erwartet)` ist der Anpassungstest mit k−1
Freiheitsgraden. Die Ergebnisse sind Anzeigetexte: lesbar und
kopierbar, aber nicht rechnerisch weiterverwendbar.

Zwei weitere Tests teilen dieselbe Form. **anova(liste1, liste2, …)** ist die einfache Varianzanalyse über zwei oder mehr Gruppen (ungleiche Längen sind erlaubt) und meldet F mit seinem p-Wert:

```epher
anova({1, 2, 3}, {4, 5, 6}, {7, 8, 9})
```

```text
F = 27, p = 0.001
```

**ttestpaired(a, b)** ist der gepaarte t-Test: Er bildet die Differenzen zweier gleich langer Listen und prüft sie gegen 0, der Klassenzimmer-Test „vorher und nachher“:

```epher
ttestpaired({80, 85, 90}, {82, 84, 91})
```

```text
t = -0.7559, p = 0.5286
```

### 1.23 Datenplots

Die Graph-Familie nimmt auch Listen: ein Streudiagramm, ein
Histogramm und ein Kastendiagramm. Ein Datenplot gehört wie ein
Sonnensystem allein zum Feld, der neueste Befehl gewinnt, und
`graph clear` leert es.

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

**scatter(xs, ys)** zeichnet die Punkte und, ab zwei Punkten, die
Ausgleichsgerade mit der Beschriftung `y = a*x + b (r = …)` in der
Legende. **histogram(daten[, bins])** zeichnet ein
Häufigkeitshistogramm; die Klassenzahl ist optional (standardmäßig
nach Sturgess Regel) und muss eine ganze Zahl zwischen 1 und 50 sein.
**boxplot(daten)** zeichnet das Kastendiagramm: Minimum, Q1, Median,
Q3, Maximum, mit Antennen bis zu den Extremen. Das Fenster öffnet sich passend zu den Daten, die `from a to b`-Schlüsselwörter gelten weiterhin nicht, und sobald der Plot gezeichnet ist, zoomt er genau wie ein Kurven-Plot: das Mausrad, eine Pinch-Geste und der Zoom-Regler funktionieren, und der Export speichert, was das Panel zeigt.

Ein drittes, optionales Wort wählt das Modell: `graph scatter(xs, ys, quadreg)` (oder expreg, powreg, logreg) zeichnet diesen Fit statt der Geraden.
### 1.24 Zufallszahlen

`random()` zieht eine gleichverteilte Zahl aus `[0, 1)`, `random(a, b)`
eine aus `[a, b)`, und `randint(a, b)` eine ganze Zahl aus dem
geschlossenen Bereich `[a, b]`, ein Würfelwurf:

```epher
randseed(7)
randint(1, 6)
```

```text
7
3
```

Die Folge ist reproduzierbar: `randseed(n)` setzt den Generator mit `n`
neu und meldet es, sodass derselbe Seed in jeder Sitzung und jeder
Oberfläche dieselben Ziehungen wiederholt.

**randn(mu, sigma)** zieht aus der Normalverteilung mit Mittelwert mu und Standardabweichung sigma (Desmos nennt sie randomNormal, TI nennt sie randNorm):

```epher
randseed(7)
randn(0, 1)
```

```text
7
1.36499229746
```

Derselbe Seed wiederholt dieselben Züge, genau wie bei den gleichverteilten.

### 1.25 Einheiten und Umrechnung

Eine Zahl mit einer Einheit dahinter wird zu einer *Größe*: dem Wert in
SI-Einheiten plus seinen Dimensionen. Die Einheitentabelle umfasst die
SI-Basis- und -abgeleiteten Einheiten (`m`, `s`, `kg`, `A`, `K`, `mol`,
`cd`, `Hz`, `N`, `Pa`, `J`, `W`, `C`, `V`, `F`, `ohm`, `S`, `Wb`, `T`,
`H`, `lm`, `lx`, `Bq`, `Gy`, `Sv`), die Alltagseinheiten (`min`, `hr`,
`d`, `yr`, `L`, `t`, `bar`, `atm`, `torr`, `psi`, `eV`, `mile`, `yd`,
`ft`, `inch`, `nmi`, `lb`, `oz`, `gal`, `qt`, `pt`, `mph`, `knot`) und
die Astronomie-Suffixe aus Abschnitt 1.29. Zusammengesetzte Einheiten
verkettet: `60 mile/hr` und `5 m/s^2` sind einzelne Einheiten.

```epher
60 mile/hr
```

```text
60 mile/hr
```

Die SI-Vorsätze skalieren jede davon: `k M G T m µ n p` sind Kilo,
Mega, Giga, Tera, Milli, Mikro, Nano, Piko, `5 km`, `3 MPa`, `1 GHz`
funktionieren alle, und `2 kg` ist das Kilogramm selbst.

Die Dimensionen werden geprüft: Addition oder Vergleich von Größen mit
verschiedenen Einheiten meldet einen Fehler, statt Meter und Sekunden
zu mischen:

```epher
5 m + 3 s
```

```text
error: dimension error: cannot add 5 m and 3 s
```

Die Arithmetik setzt die Dimensionen zusammen: `5 m * 3 m` ist
`15 m^2`, `(3 m)^2` ist `9 m^2`, `sqrt(4 m^2)` ist `2 m`, und ein
ganzer Ausdruck, dessen Dimensionen sich wegheben, ist wieder eine
gewöhnliche Zahl (`5 m / 5 m` ist `1`). Ergebnisse bevorzugen den
exakten abgeleiteten Namen, wenn die Dimensionen passen,
`5 kg * 3 m / 1 s^2` antwortet `15 N`.

**Umrechnung.** `expr in Einheit` (oder `expr -> Einheit`) zeigt eine
Größe in der genannten Einheit; die Dimensionen müssen übereinstimmen.
`in` bindet am lockersten der Operatoren, also rechnet
`5 m + 3 m in km` die ganze Summe um:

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

Temperaturskalen (Celsius, Fahrenheit) sind hier keine Einheiten,
Kelvin schon, und `K` funktioniert wie jede andere.


### 1.26 Bitoperationen

Die Basisschreibweisen aus Abschnitt 1.15 sind dafür gemacht:
`0b101`, `0o17`, `0xFF`. Die Bitoperatoren arbeiten mit ganzen Zahlen
und antworten mit exakten ganzen Zahlen:

```epher
0xFF & 0x0F
```

```text
15
```

| Operator | Bedeutung |
|---|---|
| `a & b` | bitweises Und |
| `a \| b` | bitweises Oder |
| `a xor b` | bitweises exklusives Oder |
| `~a` | bitweises Nicht (Zweierkomplement) |
| `a << n` | links schieben (mal 2^n) |
| `a >> n` | rechts schieben, arithmetisch (durch 2^n, abrunden) |

Die Ergebnisse sind exakte `big`-Ganzzahlen, also behält `1 << 60`
jede Ziffer. Die Wortbreite ist standardmäßig 64 Bit: Ergebnisse
werden als vorzeichenbehaftetes Zweierkomplement gelesen, also ist
`~0` = -1 und `1 << 100` wickelt auf 0. `bits(n)` ändert die Wortbreite
auf 8, 16, 32 oder 64, und `bits()` meldet sie:

```epher
bits(8)
~0
```

```text
8
-1
```

Eine negative Verschiebung kehrt die Richtung um (`8 << -1` ist `4`).
Das boolesche `and` und `or` behalten ihre Bedeutung; `&` und `|` sind
die Bit-Schreibweisen.


### 1.27 Implizite Beziehungen

Eine Gleichung mit zwei Unbekannten wird als Kurve gezeichnet: die Graph-Familie tastet die Beziehung mit Marching Squares ab und zeichnet ihre Null-Kontur. Kreis, Parabel und senkrechte Gerade, je ein Befehl:

```epher
graph x^2 + y^2 == 1
```

```epher
graph y == x^2
```

```epher
graph x == 2
```

Die Beziehung wird über dem Quadrat aus `from a to b` (oder dem Standardfenster) abgetastet, also passt `graph x^2 + y^2 == 1 from -2 to 2` das Fenster an den Kreis. Alles, was eine Kurve kann, gilt auch hier: die Legende beschriftet die Gleichung, die Schieber animieren ihre Konstanten, und das Bild zoomt, verschiebt und exportiert wie jedes andere. Die Ungleichungsfüllungen (`y < …`, `y > …`) bleiben schattierte Kurven; eine Beziehung hat keine Punkte von Interesse.


### 1.28 Matrizen

Eine Matrix ist ein Zahlenraster, geschrieben als Zeilen aus Listen:
`[[1, 2], [3, 4]]` ist die 2×2-Matrix. `+` und `-` wirken elementweise
(gleiche Formen), `*` ist das Matrixprodukt, eine Zahl skaliert
elementweise, und `^` ist die ganzzahlige Matrixpotenz (`A ^ 0` ist
die Einheitsmatrix, Potenzen brauchen also quadratische Matrizen).
`M[2][1]` ist das Element in Zeile 2, Spalte 1, Zeilen indizieren wie
Listen, ab 1.

```epher
[[1, 2], [3, 4]] * [[5, 6], [7, 8]]
```

```text
[[19, 22], [43, 50]]
```

Die Matrixfunktionen decken den Klassenraum-Bedarf: `det(M)` (nur
quadratisch), `inv(M)` (singuläre Matrizen sind ein Fehler),
`transpose(M)`, `trace(M)` (quadratisch), `dim(M)` (die Liste
`{Zeilen, Spalten}`) und `ref(M)` mit `rref(M)` für die
Zeilenreduktion. Lineare Gleichungssysteme lösen sich über rref auf
der erweiterten Matrix:

```epher
rref([[2, 1, 5], [1, -1, 1]])
```

```text
[[1, 0, 2], [0, 1, 1]]
```

Die Zeilen lesen `x = 2`, `y = 1`, die letzte Spalte der reduzierten
erweiterten Matrix. Exakte Brüche erscheinen in Matrizen wie in
Listen, also zeigt `inv([[1, 2], [3, 4]])` `[[-2, 1], [3/2, -1/2]]`.


### 1.29 Astronomie und das Sonnensystem

epher spricht Astronomie: Einheitssuffixe, physikalische Konstanten,
Kalender- und Zeitfunktionen sowie eine Live-Ephemeride für Sonne, Mond,
Planeten und Pluto. Alles funktioniert offline.

**Einheiten, die Astronomie sprechen.** Schreiben Sie eine Zahl gefolgt von
einem Einheitssuffix, und epher rechnet sofort in SI-Einheiten um:

| Suffix | Einheit | Rechnet um in |
|---|---|---|
| `AU` oder `au` | astronomische Einheit | Meter |
| `pc` | Parsec | Meter |
| `ly` | Lichtjahr | Meter |
| `deg` | Grad | Radiant |
| `arcmin`, `arcsec` | Bogenminute, Bogensekunde | Radiant |
| `min`, `hr`, `d`, `yr` | Minute, Stunde, Tag, julianisches Jahr | Sekunden |
| `Jy` | Jansky | W m-2 Hz-1 |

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

Ein ausgearbeitetes Beispiel je Suffix, zum Kopieren:

| Suffix | Testen | Ergebnis |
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

Die Suffixe gehören zur Grammatik: Keine benutzerdefinierte Konstante kann
ändern, was `3.2 AU` bedeutet, und `h` bleibt die Planck-Konstante; Stunden
schreiben Sie als `hr`. Funktionen liefern Zahlen in natürlichen Einheiten;
ein Suffix wandelt eine Zahl in SI um, daher ist `mag2jy(20)` ein
Jansky-Wert und `mag2jy(20) Jy` derselbe Fluss in Watt pro Quadratmeter
Hertz.

**Astronomische Konstanten.** `au`, `pc`, `ly`, `c`, `g`, `h`, `h_bar`,
`k_b`, `sigma_sb`, `m_sun`, `r_sun`, `l_sun`, `m_earth`, `r_earth`, `m_moon`, `r_moon` wirken
wie `pi` und lassen sich wie jede Konstante überschatten.

Ein Beispiel je Konstante, zum Kopieren:

| Konstante | Größe | Testen | Ergebnis |
|---|---|---|---|
| `au` | astronomische Einheit | `1 au in km` | `149597870.7 km` |
| `pc` | Parsec | `pc / au` | `206264.806247` |
| `ly` | Lichtjahr | `ly / au` | `63241.0770843` |
| `c` | Lichtgeschwindigkeit (m/s) | `c / 1000` | `299792.458` (km/s) |
| `g` | Normalfallbeschleunigung (m/s²) | `g` | `9.80665` |
| `h` | Planck-Konstante (J·s) | `h` | `0.000000000000000000000000000000000662607015` |
| `h_bar` | reduzierte Planck-Konstante | `h_bar` | `0.000000000000000000000000000000000105457181765` |
| `k_b` | Boltzmann-Konstante (J/K) | `k_b` | `0.00000000000001380649` |
| `sigma_sb` | Stefan-Boltzmann-Konstante | `sigma_sb * 5772 ^ 4` | `12902411456/205` (die Strahlungsflussdichte der Sonnenoberfläche, rund 62,9 MW/m²) |
| `m_sun` | Sonnenmasse (kg) | `m_sun / m_earth` | `332954.355179` |
| `r_sun` | Sonnenradius (m) | `r_sun / r_earth` | `109.197928112` |
| `l_sun` | Sonnenleuchtkraft (W) | `l_sun / (4 * pi * (1 au) ^ 2)` | `1361.16646541` (die Solarkonstante) |
| `m_earth` | Erdmasse (kg) | `m_earth / m_moon` | `81.342958322` |
| `r_earth` | Erdradius (m) | `r_earth / r_moon` | `3.66697363877` |
| `m_moon` | Mondmasse (kg) | `m_moon / m_earth` | `0.0122936271391` |
| `r_moon` | Mondradius (m) | `r_earth / r_moon` | `3.66697363877` |


**Datum und Zeit.** `jd(y, m, d [, hr])` und `mjd(...)` rechnen ein
Kalenderdatum in eine julianische Date um, `now()` liest den aktuellen
Zeitpunkt:

```epher
jd(2000, 1, 1, 12)
```

```text
2451545
```

`delta_t(jd)` ist die Korrektur TT - UT1, und `lst(jd, lon)` ist die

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

**Ein Julianisches Datum zurücklesen.** Ein Julianisches Datum ist nur eine Tageszahl; es braucht eine Übersetzung, bevor es als Datum lesbar ist. Die Standardumrechnung der Astronomie (Meeus, „Astronomical Algorithms“, Kap. 7; die IAU-SOFA-Routine `jd2cal`) verwandelt ein JD in das **Gregorianische Kalenderdatum** und die **UT-Uhrzeit**; die Schreibweise ist der **ISO-8601**-Zeitstempel, wie ihn JPL Horizons und astropy ausgeben. epher hat alle drei Formen eingebaut: `date(jd)` liefert `{year, month, day}`, `time(jd)` die Uhrzeit als `{hour, minute, second}` in UT, und `iso(jd)` schreibt den Moment als `YYYY-MM-DDTHH:MM:SS`-Text:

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

Alle drei sind die exakte Umkehrung von `jd()`: `jd()` über das, was `date()` liefert, ergibt wieder das ursprüngliche JD. Der Kalenderwechsel von 1582-10-15 ist abgedeckt: JDs ab `2299160.5` lesen sich als Gregorianische Daten, frühere als Julianische, und `iso(0)` ist die Epoche selbst, `-4712-01-01T12:00:00`. `time()` rundet auf die nächste Sekunde; `iso()` lässt eine halbe Sekunde in den nächsten Tag übertragen, damit die Zeitangabe zum Moment bleibt. JDs unter `0` liegen außerhalb des Kalenderbereichs und werfen einen Domänenfehler.
lokale Sternzeit in Stunden bei einem Ost-Längengrad in Grad.

**Stunden, Minuten und Sekunden.** `hms2deg(h, m, s)` rechnet Rektaszension
in Grad um, `dms2deg(d, m, s)` einen sexagesimalen Winkel, und
`deg2hms(x)` / `deg2dms(x)` schreiben einen Winkel als Text zurück:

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

**Der Himmel, in Zahlen.** Jeder Zugriffsfunktion geben Sie eine
Körpersnummer: Merkur 1, Venus 2, Mars 4, Jupiter 5, Saturn 6, Uranus 7,
Neptun 8, Pluto 9, Sonne 10, Mond 11 (Die Erde ist 3, die Beobachterin,
niemals ein Ziel).

| Funktion | Bedeutung |
|---|---|
| `ra(b, jd)`, `decl(b, jd)` | geozentrische Rektaszension und Deklination (Grad) |
| `dist(b, jd)` | Entfernung in AE |
| `alt(b, jd, lat, lon)`, `az(b, jd, lat, lon)` | topozentrische Höhe und Azimut (Grad, wahr) |
| `rise(b, jd, lat, lon)`, `set(...)`, `transit(...)` | Ereignisse des lokalen Sonnentags, als julianische Dates |
| `mag(b, jd)` | scheinbare Helligkeit |
| `phase(b, jd)`, `illum(b, jd)` | Phasenwinkel (Grad) und beleuchteter Anteil |
| `diam(b, jd)` | scheinbarer Durchmesser (Grad) |
| `satx(5, s, jd)`, `saty(5, s, jd)`, `satz(5, s, jd)` | ein Jupitermond (s 1-4: Io, Europa, Ganymede, Callisto) oder Saturnmond (s 1-8: Mimas, Enceladus, Tethys, Dione, Rhea, Titan, Hyperion, Iapetus), in Planetenradien (x west, y nord, z zum Beobachter) |
| `satsep(5, s, jd)` | Abstand des Mondes vom Planetenzentrum, in Bogensekunden |
| `satphen(5, s, jd)` | Zustand des Mondes: 0 sichtbar, 1 Durchgang, 2 verfinstert (okkultiert), 3 im Schatten, 4 Schattendurchgang |

```epher
decl(10, jd(2000, 6, 21, 1.8))
```

```text
23.437882351
```

Die übrigen Zugriffe im Einsatz, je ein Beispiel (die Daten gelten für Greenwich, 51.4779 N, 0 O):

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

rise, set und transit antworten in Julianischen Daten; `iso()` (oben) liest sie zurück:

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

Breiten und Längen sind Grad, Ost positiv. Positionen sind geozentrisch,
außer ein Beobachter ist angegeben. Pluto rechnet mit einer genäherten
Bahn, ehrlich auf etwa eine Bogenminute, weit unter der Genauigkeit der
anderen Körper; Sonnen- und Mondfinsternisse sowie Konjunktionssuchen sind
nicht enthalten.

**Optik und Licht.** `kepler(M, e)` löst die Kepler-Gleichung,
`airmass(alt)` ist die sec(z)-Luftmasse, `dawes(d)` das Auflösungsvermögen
eines d-Millimeter-Objektivs in Bogensekunden, und `dist_mod(mu)` rechnet
ein Entfernungsmodul in Parsec um.

`mag2jy(m)` und `jy2mag(f)` rechnen zwischen Magnitude und Flussdichte um:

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

**Jahreszeiten.** `march_equinox(year)`, `june_solstice(year)`,
`september_equinox(year)` und `december_solstice(year)` liefern die
julianische Date jedes Jahreszeitenbeginns:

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

**Das Sonnensystem in 3D.** Der Befehl `solar3d` zeichnet das ganze
System: die Sonne und die neun Planeten (Merkur bis Neptun und Pluto),
jede Bahn als Kurve, jeden Planeten als Punkt, mit einer verblassenden
Spur, die zeigt, wo er gerade war und in welche Richtung er sich bewegt.
Der Mond wird nicht gezeichnet: In diesem Maßstab liegt er innerhalb eines
Pixels auf der Erde. Die Zeile unter dem Titel nennt den Zeitpunkt, den
Sie gerade sehen, als UTC-Datum und Uhrzeit mit dem julianischen Datum
daneben (`2020-07-01 00:00 UTC · JD 2459031.5`), und folgt dem Zeitregler,
während er sich bewegt:

```epher
solar3d jd(2020, 7, 1)
```

Jede Solarfläche hat einen Zeitregler. Ist die Zeit eine Konstante, die
Sie einstellen können, ist der Regler diese Konstante: Geben Sie die Zeit
als `const t = now(); solar3d t` an und drücken Sie die Wiedergabetaste,
um die Planeten zuzusehen. Ein fester Zeitpunkt wie
`solar3d jd(2020, 7, 1)` oder `solar3d now()` erhält einen eigenen Regler
mit der Beschriftung `t`, der an den gezeichneten Zeitpunkt gebunden ist:
Ziehen oder spielen Sie ihn, und die Szene bewegt sich, während Ihr
Ausdruck genau wie getippt im Verlauf bleibt. Der Wert des Reglers zeigt
dasselbe Datum und julianische Datum, und seine Spur bleibt beim Ziehen
stehen (ein Zug verschiebt das Datum proportional zum Zeiger; die Spur
zentriert sich nur neu, wenn sich die Fläche ändert: ein neuer Ausdruck,
ein Umschalten in der Legende, eine Voreinstellung, ein Wechsel des
Durchlaufs oder der Start der Wiedergabe). Die **Sweep**-Steuerung unter dem Zeitregler wählt,
was ein Wiedergabezyklus abdeckt: **Inner** ist ein Umlauf des Mars,
**Giants** einer des Jupiter, **All** die äußerste sichtbare Bahn, sodass
Sie die inneren Planeten beobachten können, während das ganze System
sichtbar bleibt. Sie startet bei **All** und zeigt an, welcher Bereich
gilt; ein neuer Solarausdruck oder **Clear graph** setzt sie auf **All**
zurück.

Die Sonne wird immer angezeigt und hat kein Kästchen; sie wird zuletzt
gezeichnet, sodass die Planeten sie nie verdecken. Haken Sie einen
Planeten in der Legende ab, um seine Bahn, Spur und seinen Punkt
auszublenden (der Rahmen passt sich dem Rest an, und ein **All**-Durchlauf
folgt), oder nutzen Sie die **Show**-Schaltflächen neben der Legende:
**Inner** zeigt Merkur bis Mars, **Giants** Jupiter bis Neptun, **All**
alle Planeten einschließlich Pluto. Die Punkte behalten ihre Größe bei
jedem Zoom (Planeten 4 Pixel breit, die Sonne 6), sodass hineinzoomen die
Bahnen öffnet, statt die Planeten zu vergrößern. Ziehen Sie oder nutzen
Sie die Pfeiltasten zum Drehen, `clear` zum Leeren und
`solar3d save file.svg`, um das zu exportieren, was die Fläche zeigt, ausgeblendete
Planeten weggelassen, in der TUI wie in den Apps. Die Zeile unter dem Plot
sagt dasselbe in Kurzform: ziehen zum Drehen, scrollen oder pinchen zum
Zoomen, Pfeiltasten zum Drehen, einen Planeten abwählen, um ihn
auszublenden, der Durchlauf legt fest, was ein Wiedergabezyklus abdeckt,
und die Wiedergabetaste lässt den Zeitregler laufen.

Die Ephemeride rechnet das Crate solar-ephemeris
(github.com/Protonmatter/sol), geprüft gegen JPL Horizons; Dank an seinen
Autor. Die Genauigkeit ist bogensekundenklassig für Sonne, Mond und
Planeten über etwa 5000 Jahre um die Gegenwart.
**Drehungen: Quaternionen.** Eine Quaternion ist eine Zahl mit vier Teilen, die eine
Drehung trägt. epher behandelt Quaternionen vollständig in Abschnitt 1.30: die
Algebra, die Drehungsabbildung, Rotationsmatrizen, Slerp und die reservierten
Namen `j` und `k`. Der astronomische Teil der Geschichte ist der Horizont:
`qeq2hor` unten dreht einen äquatorialen Einheitsvektor in das System des
Beobachters, sodass eine einzige Drehung einen Stern von Rektaszension und
Deklination zu Höhe und Azimut trägt.

**Der Horizont als Drehung.** `qeq2hor(jd, lat, lon)` liefert das
Quaternion, das einen äquatorialen Einheitsvektor in das Horizontsystem
des Beobachters dreht, dessen Achsen Ost, Nord und Oben sind. Ein Stern
ist ein Einheitsvektor aus seiner `ra` und `decl`; dreht man ihn und
liest Höhe und Azimut zurück, stimmen sie mit `alt`/`az` überein (auf die
Bogensekunde für Stern oder Planet; für den Mond nimmt man `alt`/`az`
selbst, denn seine Parallaxe ist fast ein Grad):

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

Die beiden Differenzen liegen im Bogensekundenbereich; die Parallaxe der
Sonne (8,8 Bogensekunden) ist der größere Anteil, deshalb stimmt ein
Stern bis auf Rundung. Konstanten und Funktionen stehen in der
[Referenz](../../reference/#9-built-in-constants).


### 1.30 Quaternionen

Eine Quaternion ist eine Zahl mit vier Teilen, geschrieben `w + xi + yj + zk`
mit dem Skalarteil zuerst. Sie erweitert die komplexen Zahlen (Abschnitt
1.18): Wo ein komplexer Wert die eine Einheit `i` hat, hat eine Quaternion
drei, `i`, `j` und `k`, deshalb ist die vierteilige Summe ein einziges
Literal:

```epher
1 + 2i + 3j + 4k
```

```text
1 + 2i + 3j + 4k
```

`quaternion(w, x, y, z)` schreibt denselben Wert, Teile der Reihe nach:

```epher
quaternion(1, 2, 3, 4)
```

```text
1 + 2i + 3j + 4k
```

Die Teile kommen mit `re`, `im`, `qw`, `qx`, `qy` und `qz` wieder heraus:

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

Die Anzeige bleibt kurz, wo es geht: Eine Quaternion ohne Vektorteil druckt
als einfache Zahl, eine ohne Skalarteil druckt ohne ihn.

```epher
qw(1 + 2i + 3j + 4k)
ln(qaxis({0, 0, 1}, 90 deg))
```

```text
1
0.785398163397k
```

(Der Logarithmus wird unten erklärt.)

**Die Algebra.** Die Multiplikation ist Hamiltons: Jede Einheit quadriert
zu -1, und verschiedene Einheiten antikommutieren, `i * j = k`, während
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

Reelle Zahlen und komplexe Werte wirken direkt mit; die Antwort ist eine
Quaternion. Größen, Listen, Matrizen und die exakten Zahltypen werden nicht
in Quaternionen überführt.

```epher
2 * (1 + 2i + 3j + 4k)
(1 + 2i) * quaternion(0, 0, 0, 1)
```

```text
2 + 4i + 6j + 8k
-2j + k
```

Eine Gewohnheit gilt es zu lernen: Die Einheiten binden sich an ihre Zahl
wie in der Algebra, sodass in `4k * q` die Multiplikation vor der
`+`-Kette passiert. Nur der `4k`-Teil trifft `q`:

```epher
1 + 2i + 3j + 4k * quaternion(2, 0, 0, 1)
(1 + 2i + 3j + 4k) * quaternion(2, 0, 0, 1)
```

```text
-3 + 2i + 3j + 8k
-2 + 7i + 4j + 9k
```

Klammern Sie das ganze Literal, wenn Sie das ganze Produkt meinen. Das ist
dieselbe Regel, die Python für seine komplexen Literale verwendet.

Der Rest des Werkzeugkastens: die konjugierte Quaternion, der Betrag, die
Einheitsquaternion, die Inverse und die Division (die mit der Inversen
multipliziert):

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

`q * qinv(q)` ist 1 bis auf Fließkomma-Rundung, weil die Inverse durch die
quadrierte Größe teilt. Gleichheit vergleicht Teil für Teil; es gibt keine
Ordnung auf Quaternionen, und `q == 3` ist ein Typfehler, nicht falsch.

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

**Quaternionen tragen Drehungen.** Eine Einheitsquaternion kodiert eine
Drehung um einen Winkel um eine Achse. `qaxis(axis, angle)` baut die
Drehung: Die Achse ist eine 3-Elemente-Liste, der Winkel ist im Bogenmaß,
und `90 deg` rechnet Grad um. `qrot(q, v)` dreht den 3-Elemente-Vektor
`v` um `q`; `q * {1, 0, 0}` wird abgelehnt, denn gedreht wird über den
Namen:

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

Die winzige erste Koordinate ist Fließkomma-Rundung, keine falsche Antwort:
`cos(45 deg)` ist kein exakter binärer Bruch.

Die Multiplikation von Quaternionen verkettet Drehungen, der rechte zuerst:
In `qrot(p * q, v)` dreht `q` das `v`, dann dreht `p` das Ergebnis:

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

`{1, 0, 0}` bleibt von der Drehung um `x` unberührt und landet auf `y`;
`{0, 0, 1}` wird durch die `x`-Drehung zu `-y` und dann durch die
`z`-Drehung zu `x`.

Jede Drehung hat zwei Namen: `q` und `-q` sind dieselbe Drehung. `qangle`
antwortet mit einem Winkel in `0..2pi`, also lesen sich die beiden Namen
als `t` und `2pi - t`:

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

`q2m` und `m2q` überbrücken zur 3x3-Rotationsmatrix. Die Brücke folgt
SPICEs Konvention, und `m2q` antwortet immer mit dem Vertreter, dessen
Skalarteil nicht negativ ist:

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

Eine 120-Grad-Drehung um die Diagonale trägt `x` zu `y` zu `z`, deshalb ist
die Matrix eine Permutation der Einheitsmatrix (bis auf Rundung).

**Exponential, Logarithmus und Potenzen.** Für eine Einheitsquaternion
sind `exp` und `ln` die Drehungsabbildung: `exp(u * a)` ist die Quaternion
`cos(a) + u * sin(a)`, und `ln` geht den anderen Weg und antwortet mit der
Achse `u` mal dem kodierten Winkel. `exp(quaternion(0, 0, 0, pi / 2))` ist
die Kodierung eines Vierteldrehs, `k`, und `ln` einer 90-Grad-Drehung
antwortet mit der Achse mal 45 Grad:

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

`sqrt` halbiert die Drehung, `^` mit einer ganzen Zahl wiederholt sie, und
`exp(ln(q))` kommt exakt zurück:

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

Die Wurzel der 90-Grad-Drehung ist die 45-Grad-Drehung, und die dritte
Potenz der 30-Grad-Drehung ergibt die 90-Grad-Drehung.

`log` bleibt dezimal, auch bei Quaternionen: Es ist `ln(q)` geteilt durch
`ln(10)`, Teil für Teil. Nehmen Sie `ln` für die Drehungsabbildung und
`log`, wenn Sie den Zehnerlogarithmus wollen:

```epher
log(qaxis({0, 0, 1}, 90 deg))
```

```text
0.34109408846k
```

Die trigonometrische Familie (`sin`, `cos` und Freunde) lehnt Quaternionen
ab.

**Interpolation: qslerp.** `qslerp(q1, q2, t)` geht den kürzesten Weg
zwischen zwei Drehungen auf der Kugel der Einheitsquaternionen: `t = 0`
antwortet `q1`, `t = 1` antwortet `q2`, und Werte außerhalb von `[0, 1]`
gehen denselben Großkreis weiter entlang:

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

Die erste ist der halbe Weg, 45 Grad um `z`; die zweite ist die
60-Grad-Drehung zwischen 30 und 90; die dritte geht 20 Prozent über den
90-Grad-Endpunkt hinaus, bis 108 Grad.

Die Namen `i`, `j` und `k` sind reserviert und können nie neu zugewiesen
werden (Abschnitt 1.5). Ein Funktionsparameter namens `k` bleibt Ihr: Die
Reservierung schützt die Einheiten, nicht Ihren Wortschatz.

Quaternionen bewähren sich im Astronomie-Abschnitt: `qeq2hor`
(Abschnitt 1.29) baut die Drehung vom Äquatorsystem zum Horizont, sodass
eine einzige Drehung einen Stern von Rektaszension und Deklination zu
Höhe und Azimut trägt.

### 1.31 Finanzen

epher spricht Geld genauso wie Astronomie: ein Zeitwert-Löser, eine
Darlehensabrechnung, Zinsen und Cashflow-Analyse, alles offline. Alles
in diesem Abschnitt liefert schlichte Zahlen, keine
Währungszeichenketten: die Antworten sind währungsneutral und
fließen direkt in die weitere Rechnung zurück. Zinssätze sind stets
pro Periode als Bruchteil: `0.08/12` ist ein Jahreszins von 8 %,
monatlich verrechnet, und `0.01` ist 1 % (das %-Nachzeichen aus 1.2
funktioniert auch: `6 * 100%` ist 0.06).

**Die Vorzeichenkonvention.** Der Löser folgt dem
Taschenrechner-Standard (TI): Geld, das Sie ausgeben, ist negativ,
Geld, das Sie erhalten, positiv. Bei einem aufgenommenen Darlehen ist
die Auszahlung negativ und die Zahlungen sind positiv; beim Sparplan
sind die Einzahlungen negativ und das gesammelte Guthaben positiv.
Ein stimmiger Satz aus fünf Feldern bringt den Saldo auf null:

```text
pv*(1+r)^n + pmt*(1+r*begin)*((1+r)^n - 1)/r + fv = 0
```

Verdrehte Vorzeichen (Darlehen und Zahlungen beide negativ) lesen
sich als „das Geld geht nie auf“, und der Löser antwortet mit einem
Domänenfehler statt einer unsinnigen Zahl.

**Die fünf Felder in klaren Worten.** Die Buchstaben stammen aus der
Taschenrechner-Tradition; einmal erklärt, sind sie leicht. Eine
Periode ist ein Schritt des Problems: ein Monat bei einem monatlichen
Darlehen, ein Jahr bei einem jährlichen. Der Satz heißt in diesem
Leitfaden stets `r`, nie `i` - `i` ist die imaginäre Einheit (1.18):

| Feld | Klare Worte |
|---|---|
| `n` | die Periodenzahl: wie viele Zahlungen oder Zinsschritte es gibt. Ein monatlich abgerechnetes 30-Jahre-Darlehen läuft n = 360 Perioden. |
| `r` | der Zinssatz pro Periode als Bruchteil (0.01 ist 1 %). Ein Jahreszins von 8 %, monatlich abgerechnet, ist r = 0.08/12. |
| `pv` | der Barwert: was das Darlehen oder die Summe heute wert ist - der geliehene Betrag oder der heute gezahlte Preis. |
| `pmt` | die Zahlung: der feste Betrag, der jede Periode den Besitzer wechselt. |
| `fv` | der Endwert: der Saldo, wenn die letzte Periode abgeschlossen ist. 0 bei einem getilgten Darlehen; das Sparziel bei einem Plan. |
| `begin` | 0, wenn Zahlungen am Ende jeder Periode fallen (Standard), 1 am Anfang (Miete, die meisten Gehälter). |

**Der Zeitwert-Löser.** Fünf Funktionen beantworten ein Feld, wenn die
anderen vier gegeben sind. Jeder Name sagt, welches Feld er beantwortet:

| Funktion | Beantwortet |
|---|---|
| `tvm_pmt(n, r, pv, fv)` | die Zahlung |
| `tvm_n(r, pv, pmt, fv)` | die Periodenzahl |
| `tvm_i(n, pv, pmt, fv)` | den Zinssatz pro Periode (der einzige Name mit dem alten Buchstaben; der Satz selbst heißt hier immer `r`) |
| `tvm_pv(n, r, pmt, fv)` | den Barwert |
| `tvm_fv(n, r, pv, pmt)` | den Endwert |

Die klassische 8-%-Hypothek: 360 monatliche Zahlungen von 733.76 auf
ein Darlehen von 100,000:

```epher
tvm_pmt(360, 0.08/12, -100000, 0)
```

```text
733.764573879
```

Die Zinsen über die Laufzeit sind Zahlung mal Anzahl minus Darlehen:

```epher
tvm_pmt(360, 0.08/12, -100000, 0) * 360 - 100000
```

```text
164155.246597
```

`tvm_i` liest den Zinssatz aus einer quoted Zahlung zurück (knapp
unter 8 %/12, weil 733.76 gerundet ist):

```epher
tvm_i(360, -100000, 733.76, 0)
```

```text
0.00666661199068
```

`tvm_n` beantwortet „wie lange“. 900 statt der Mindestrate im Monat:

```epher
tvm_n(0.08/12, -100000, 900, 0)
```

```text
203.163223431
```

Rund 203 Monate statt 360. Und das Angebot der Bank prüft sich
selbst: ein Darlehen von 100,000 bei 5 % mit 536.82 im Monat ist
wirklich 30 Jahre:

```epher
tvm_n(0.05/12, 100000, -536.82, 0)
```

```text
360.002521488
```

(Beachten Sie die gedrehten Vorzeichen: hier ist das Darlehen
empfangenes Geld, also positiv, und die Zahlungen sind negativ.)

`tvm_fv` wächst einen Sparplan: 200 im Monat, 40 Jahre bei 6 %:

```epher
tvm_fv(480, 0.06/12, 0, -200)
```

```text
398298.146866
```

`tvm_pv` bepreist einen Zahlungsstrom: was ein Fonds heute halten
muss, um 20 Jahre lang 1,500 im Monat zu zahlen, bei 5 %:

```epher
tvm_pv(240, 0.05/12, 1500, 0)
```

```text
-227287.969611
```

Die Antwort ist negativ, weil der Kauf des Fonds heute ausgehendes
Geld ist. Die andere Richtung, wie viel im Monat beiseitelegen für
ein Ziel, fragt `tvm_pmt` mit dem Ziel als `fv`: 50,000 in zehn
Jahren bei 5 % kosten 322 im Monat:

```epher
tvm_pmt(120, 0.05/12, 0, -50000)
```

```text
321.994242862
```

Jede der fünf nimmt ein optionales letztes Argument `begin`: 0
bedeutet Zahlungen am Periodenende (Standard), 1 am Periodenanfang
(vorschüssig, Miete, die meisten Gehälter). Zahlungen am
Periodenanfang tragen eine Periode länger Zinsen, die Hypothekenrate
fällt daher ein wenig:

```epher
tvm_pmt(360, 0.08/12, -100000, 0, 1)
```

```text
728.90520584
```

Die Zinssuche deckt 100 % pro Periode ab, die Laufzeitsuche zehn
Millionen Perioden; Probleme außerhalb dieser Bereiche (oder eine
Vorzeichenlage, die nie auf geht) melden einen Domänenfehler, der
nennt, was versucht wurde.

**Amortisation.** `amort(p, r, n, k)` ist der Restsaldo, sobald k
Zahlungen eines Darlehens geleistet sind: `p` ist die Summe (der
geliehene Betrag), `r` der Zinssatz pro Periode, `n` die volle Zahl
der Zahlungen des Darlehens, `k` wie viele davon erledigt sind. Ein
neues Darlehen (k = 0) zeigt die Summe, ein getilgtes (k = n) null:

```epher
amort(100000, 0.08/12, 360, 120)
```

```text
87724.7039064
```

Nach zehn Jahren der 8-%-Hypothek sind noch 87,725 offen. Eine
Schleife (1.10) macht daraus den Tilgungsplan, je eine Zeile pro
fünf Jahre:

```epher
for k in 0 to 360 step 60 do amort(100000, 0.08/12, 360, k)
```

```text
{100000, 95069.8567174, 87724.7039064, 76781.5595143, 60477.9628062, 36188.1192209, 0}
```

**Zinsen.** `simple_interest(p, r, t)` ist `p*r*t` und
`compound_interest(p, r, n)` ist `p*(1+r)^n - p`; `p` ist die Summe,
`r` der Satz (im ersten Fall der Jahressatz, im zweiten der Satz pro
Periode), `t` die Jahre und `n` die Perioden. Beide antworten mit den
verdienten Zinsen, nicht mit dem Saldo:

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

Der Saldo selbst ist schlichte Arithmetik, genau das ist der Sinn
schlichter Zahlen:

```epher
1000 * 1.05 ^ 2
```

```text
1102.5
```

Zwei Alltagsraten, genauso gebaut. Der effektive Jahreszins eines
nominalen Zinses von 6 % bei monatlicher Verrechnung und die
Verdoppelungszeit der 72er-Regel bei 6 %:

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

**Cashflow-Analyse.** `npv(r, flows)` diskontiert eine
Cashflow-Liste zum Satz `r` pro Periode: `flows[1]` ist die Ausgabe heute, der
Rest trifft im Abstand einer Periode ein. `irr(flows)` findet den
Satz, bei dem der Kapitalwert null ist. Heute 100 zahlen, in den
nächsten beiden Jahren je 60 erhalten:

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

Die Anlage erwirtschaftet 13,07 %. (`500/121` ist ephers exakte
Bruchanzeige, 1.14: der Wert, dessen Dezimalzahl sich wiederholt;
`dec(500/121)` schreibt 4.13223140496.) Die Entscheidungsregel:
Nimm das Projekt, wenn `npv` zu deiner Mindestverzinsung positiv
ist, das heißt, wenn `irr` die Mindestverzinsung schlägt. Bei 15 %
scheitert dieses hier:

```epher
npv(0.15, {-100, 60, 60})
```

```text
-1300/529
```

Eine Flussliste, deren Einträge nie das Vorzeichen wechseln, hat
keinen sinnvollen Satz; `irr` meldet dafür einen Domänenfehler.

**Alltags-Einzeiler.** Die jährliche Wachstumsrate einer Anlage, die
in fünf Jahren von 1,000 auf 2,400 ging, und die reale Rendite von
7 % nominal gegen 2 % Inflation (wieder die exakte Bruchanzeige;
`dec(5/102)` ergibt 0.0490196078431):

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

Die Skriptsammlung liefert 42 fertige Finanzskripte auf diesen zehn
Funktionen mit, vier Ordner: Zinsen (interest), Investieren,
Darlehen und Sparen, jedes mit einem gegen die Engine geprüften
Transkript (scripts.html listet sie mit Einzeiler-Zusammenfassungen auf).

## 2. Die Web-App (PWA)

### 2.1 Sie öffnen

Die Web-App liegt unter:

```text
https://epher.org/pwa/
```

Keine Installation nötig. Sie funktioniert in jedem modernen Browser auf
Computer, Telefon oder Tablet.

Dieses Handbuch ist auch in die App eingebaut: öffne **Help → In-app user guide**
in der Menüleiste (tippe auf einem Telefon auf **☰**), um es in der App in
der aktuell eingestellten Sprache zu lesen. Tippe ein beliebiges Beispiel
in diesem Handbuch an, um es ins Eingabefeld zu laden. **Hilfe → Konstanten** öffnet den Konstanten-Browser: alle eingebauten Konstanten in Gruppen (Mathematik, Astronomie, Physik, Chemie), jede mit ihrem Wert und einer kurzen Beschreibung; tippe eine an, um ihren Namen ins Eingabefeld einzufügen, und das Suchfeld filtert die Liste.

### 2.2 Deine erste Berechnung

1. Klicke auf das Textfeld (es ist beim Laden der Seite bereits fokussiert).
2. Tippe einen Ausdruck, zum Beispiel `2 + 3 * 4`.
3. Drücke **Enter** oder klicke auf den Button **=**.

Das Ergebnis erscheint in großer Schrift unter dem Feld. Alles aus
Kapitel 1 funktioniert hier, einschließlich Variablen, Funktionen und
Skripten. Eine kurze einzelne Antwort bleibt in dieser Zeile. Eine
längere Antwort - das Protokoll eines Skripts mit mehreren Antworten,
eine Tabelle, eine lange Zahl - erscheint im Ergebnisbereich, dem
Bereich, der auch Graphen zeigt, mit je einer Antwort pro Zeile; auf
dem Telefon schiebt sich der Bereich von selbst ins Blickfeld. Links der Antwort sitzt ein Kopiersymbol: Ein Druck legt die Werte der Antwort in die Zwischenablage, je einer pro Zeile; lange Antworten im Ergebnisbereich kopieren genauso. Auch der Bereich selbst liest sich gut: die Setup-Echos eines Skripts stehen gedimmt unter den beschrifteten Ergebnissen, die letzte beschriftete Zeile trägt das Antwortgewicht, Matrizen erscheinen als ausgerichtete Gitter, Prüfzeilen bekommen ein Häkchen, und der Kurze-Zahlen-Schalter zeigt Werte mit sechs signifikanten Stellen (der volle Wert beim Hover); Kopieren sendet immer die Werte unverändert.

Während du einen Namen tippst, erscheint unter dem Feld eine Vorschlagsliste: die Pfeile bewegen die Markierung, **Enter** oder **Tab** übernimmt, **Esc** schließt, und ein Klick übernimmt, ohne die Tastatur zu verlassen. Jeder Vorschlag trägt eine kurze Beschreibung der Funktion oder Konstante. **F1** zeigt dieselbe Beschreibung für das Wort unter dem Cursor in der Hinweisleiste über dem Tastenfeld. Beginnt eine leere Eingabe mit einem Operator (`+ - * / ^ % !`), fügt epher `ans` ein, und die Zeile macht mit dem letzten Ergebnis weiter.

Das Tastenfeld auf dem Bildschirm tippt für dich, genau als hättest du die Tasten gedrückt. Seine Bänke decken die ganze Sprache ab: `123` Ziffern und Operatoren, `trig`, `ƒ` Funktionen, `nΣ` Zahlen und Statistik, `data` Matrizen, Listen und Zeichenketten (die Bank, die `[[1, 2], [3, 4]]`, `{1, 2, 3}` und `"text"` tippt), `0x` Umwandlungen und Basen, `dist` Regressions- und Verteilungsfamilien, `$` Finanzen, `π∇` Konstanten und Graph-Befehle sowie `☉` Astronomie (die einzige Bank, die scrollt). Jede Funktion in diesem Handbuch liegt irgendwo auf einer Taste. Aktiviere **key hints** (der **?**-Button), um jede Taste zu beschriften, oder verweile auf einer Taste, um zu lesen, was sie tut.

Das Menü **Einstellungen** (das Zahnrad-Symbol oder **☰ → Einstellungen** am Telefon) enthält drei Gruppen. **Design** und **Sprache** tun, was ihre Namen sagen. **Ergebnisse** bestimmt die Darstellung der Antworten: exakte Brüche (standardmäßig an, so wird `1 / 3` als `1/3` angezeigt), die Notation (Auto, wissenschaftlich oder technisch) und Tausendertrenner. Das sind reine Anzeigeoptionen; die Werte darunter bleiben gewöhnliche Zahlen.

### 2.3 Verlauf

Jede Berechnung wird zur Verlaufsliste unter dem Ergebnis hinzugefügt,
damit du zurückscrollen und sehen kannst, was du gemacht hast. Die neuesten
Einträge erscheinen oben, und das Mülleimer-Symbol links von der
Überschrift **Verlauf** leert sie (im Terminal: Strg+L oder ein Klick
auf dasselbe Symbol). Der Verlauf bleibt erhalten, solange die Seite offen
ist. Dieselbe Zeile direkt nochmals auszuführen fügt keine zweite Kopie
hinzu, und die Liste behält die letzten 1.000 Zeilen. Um sie auf jeder
Oberfläche per Tastatur zu leeren, tippe `clear history`; deine Funktionen,
Konstanten und Variablen bleiben (genau das vergisst `reset`, und `reset`
behält den Verlauf).

Jeder Eintrag liegt zwischen dünnen Trennlinien: ein einzeiliger Ausdruck ist eine Zeile, und ein mehrzeiliges Skript ist ein Eintrag, der alle seine Zeilen zeigt. Klicke einen Eintrag an, um ihn zurück ins Eingabefeld zu laden und erneut auszuführen.

Bei leerem Eingabefeld durchlaufen die Pfeiltasten den Verlauf: **↓** lädt
den neuesten Eintrag, **↓** nochmals den davor, und **↑** geht zurück zum
neueren. Die hervorgehobene Zeile in der Liste zeigt, wo du bist, und **↑**
vom neuesten Eintrag leert das Feld. Der Lauf endet, sobald du den Text
änderst, und die Pfeile bewegen wieder den Cursor.

### 2.4 Graphen zeichnen

Tippe `graph`, gefolgt von einem Ausdruck, und drücke **Enter**:

```epher
graph x ^ 2
```

epher zeichnet die Kurve y = f(x) von x = −10 bis x = 10 unterhalb des
Eingabefelds, auf einem Raster mit beschrifteten Achsen. Du kannst jeden
Ausdruck zeichnen, auch deine eigenen Funktionen:

```epher
def f(x) = x ^ 3
graph f(x)
```

Jede `graph`-Zeile fügt demselben Plot eine weitere Kurve hinzu, jede mit
eigener Farbe. Die Kurven sind alle durchgezogen, und die Legende
und die Beschriftungen unterscheiden sie ohne Farbe.
`graph clear` leert den Plot, und ein Button **Clear graph** oben im
Graph-Panel macht dasselbe für Kurven und 3D-Flächen zusammen. Die TUI
behält den Befehl in ihrem **Graph**-Menü.

Ganz oben im Graph-Bereich, neben **Clear graph**, **Copy SVG** und
**Save PNG**, blendest du in der Symbolleiste die Liste der besonderen Punkte und die
hervorgehobenen Punkte im Plot selbst aus. Direkt über jedem Plot liegt
eine Leiste mit Symbol-Reglern, die Worte stehen im jeweiligen
Hinweisfeld: Linienstärke (0 bis 4 in Schritten von 0.1 für
2D-Kurven, 0 bis 0.4 in Schritten von 0.05 für 3D-Plots, mit 0.2 als
Vorgabe - nur der Regler der gerade sichtbaren Art wird angezeigt, und
jede Art merkt sich ihren eigenen Wert), dazu Zoom auf jedem Plot und
bei 3D und dem Sonnensystem die horizontale und vertikale
Drehgeschwindigkeit. Ein Druck auf das Symbol eines Reglers setzt diesen
Regler auf seinen Vorgabewert zurück. Jeder Eintrag in der Legende hat
ein Kästchen, standardmäßig aktiviert: Abhaken blendet eine Kurve, eine
3D-Fläche, eine Raumkurve oder einen Planeten aus dem Plot, seinen
besonderen Punkten und dem SVG-Export aus (die Sonne ist der einzige
Eintrag ohne Kästchen: sie wird immer angezeigt).

```epher
graph x ^ 2
graph x ^ 3
```

Punkte, an denen der Ausdruck keinen Wert hat (zum Beispiel eine Division
durch null), werden übersprungen und hinterlassen eine Lücke in der
Kurve. Ein Sprung, der eigentlich eine senkrechte Asymptote ist,
wird nie als Verbindungslinie gezeichnet.

#### 2.4.1 Was du zeichnen kannst

Ein Definitionsbereich deiner Wahl:

```epher
graph sin(x) from 0 to 2*pi
```

Parametrische Kurven (t läuft von 0 bis 2π):

```epher
graph param 2*cos(t), 3*sin(t)
```

Polarkurven:

```epher
graph polar 1 + cos(theta)
```

Bereiche: `y <` schattiert die Fläche unter der Kurve, `y >` schattiert darüber:

```epher
graph y < x ^ 2
```
#### 2.4.2 Den Plot lesen

**Verfolgen:** Bewege den Zeiger über den Plot oder fokussiere ihn und
drücke die Pfeiltasten. Der nächstgelegene Punkt auf einer Kurve
wird markiert, seine Koordinaten werden unter dem Plot angezeigt.

**Besondere Punkte:** Nach jedem graph-Befehl findet epher die Nullstellen
und Extrempunkte jeder Kurve und die Schnittpunkte zwischen Kurven,
markiert sie im Plot und listet sie darunter auf:

```text
root (-1, 0)   minimum (0, 0)   root (1, 0)
```

**Tabellen:** Der Befehl `table` druckt eine Wertetabelle (Zeilen, an
denen der Ausdruck keinen Wert hat, bleiben leer):

Ein optionaler `derivative <ausdruck>`-Zusatz fügt eine dritte
Spalte hinzu, die numerische Ableitung dieses Ausdrucks an jeder
Stelle x:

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

Die Tabellenzellen folgen den Ergebniseinstellungen: bei
eingeschalteten exakten Brüchen (Standard) zeigt sich ein Wert, der
ein einfacher Bruch ist, als solcher, `table x / 3 from 0 to 1
points 4` listet `1/3` statt `0.333`.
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

Zwei weitere Klauseln decken den Rest der Arbeit ab. `values <liste>` nimmt die x-Spalte aus einer Datenliste statt aus einem gleichmäßigen Raster: gib deine Daten hinein und sieh sie verwandelt:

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

Und `exact` / `approx` erzwingen die Zellanzeige für genau diese Tabelle: `exact` zeigt einfache Brüche, wo sie passen, `approx` zeigt Dezimalzahlen; jedes überschreibt die Ergebniseinstellungen für diesen einen Befehl.

#### 2.4.3 Schieberegler und Export

Definiere eine Konstante, verwende sie in einem Graphen, und unter dem
Plot erscheint ein Schieberegler. Ziehe ihn (oder bewege ihn mit den
Pfeiltasten) und jede Kurve wird neu gezeichnet:

```epher
const a = 1
graph a * x ^ 2
```

Jeder Plot zoomt auf dieselbe Weise: Rolle mit dem Mausrad darüber (oder zoome per Pinch-Geste auf einem Touchscreen) hinein und hinaus, und der Zoom-Regler über dem Plot wandert mit. Daten-Plots - Punktwolke, Histogramm und Kastendiagramm - zoomen genau wie Kurven.

**SVG kopieren** kopiert den aktuellen Plot als eigenständiges SVG-Bild
zum Einfügen in Dokumente. Die Farben sind eingebaut und der Hintergrund ist transparent, so sitzt es auf jeder Seite, Folie oder in jedem Dokument. **PNG speichern** speichert dasselbe Bild als Bitmap in doppelter Größe, damit die Kurven scharf bleiben, mit demselben transparenten Hintergrund; die Desktop-App fragt, wohin, die Web-App legt es in den Download-Ordner (oder fragt, wo der Browser es anbietet). Die Reglerzeilen und animierten Konstanten sitzen direkt
unter dem Plot, über der Liste der besonderen Punkte. Ein animierter Regler ist ein echtes Bedienelement: fasse seinen Zeiger und ziehe ihn auf einen neuen Wert (das Ziehen stoppt zuerst die Animation), oder bewege ihn mit den Pfeiltasten, während er fokussiert ist.

#### 2.4.4 3D-Flächen

`graph3d` zeichnet eine Fläche z = f(x, y) über einem quadratischen
Bereich (−5 bis 5 oder dein `from a to b`):

```epher
graph3d x ^ 2 - y ^ 2
```

Netzlinien, die näher bei dir liegen, werden kräftiger gezeichnet, sodass
die Form räumliche Tiefe bekommt. Mehrere `graph3d`-Zeilen überlagern
sich wie Kurven, und `graph3d clear` leert den Plot. Drehe die Ansicht
durch Ziehen oder fokussiere den Plot und verwende die Pfeiltasten. Die
TUI zeichnet dieselbe Fläche als ASCII-Drahtgitter; mit den Pfeiltasten
drehst du es.

Raumkurven zeichnet `param`: `graph3d param cos(t), sin(t), t` zeichnet eine Helix über den t-Bereich deiner Wahl (`from 0 to 6.28318`), standardmäßig 0 bis 2pi. Gleiches Pane, gleiches Drehen, Zoomen und Animieren.
#### 2.4.5 Animation

Jeder Schieberegler hat eine Wiedergabetaste. Sie lässt seine Konstante
den Bereich des Schiebereglers durchlaufen und beginnt danach wieder von
vorn: Der Zeiger wandert über die ganze Spur und kehrt am Ende an den
Anfang zurück. So animieren Taschenrechner üblicherweise: Du animierst einen
Parameter, und alles, was ihn verwendet, bewegt sich mit. Drücke die Taste erneut, um zu
pausieren.

Eine "Zeit"-Variable ist nur eine Konstante, die du animierst:

```epher
const t = 0
graph sin(x - t)
```

Wenn du den Schieberegler von t abspielst, wandert die Welle.
3D-Flächen animieren sich genauso. Definiere zuerst eine Konstante und
spiele dann ihren Schieberegler ab:

```epher
const a = 1
graph3d sin(a * (x ^ 2 + y ^ 2)) from -3 to 3
```

In der TUI startet und stoppt die Leertaste die Animation.

### 2.5 Installieren und offline nutzen

Die Web-App ist eine *progressive Web-App*: nach einem Besuch funktioniert
sie vollständig offline, und du kannst sie wie eine normale App
installieren.

- **Chrome, Edge oder Android:** klicke auf das Installieren-Symbol in der
  Adressleiste (oder *App installieren* im Browser-Menü) und bestätige.
- **iPhone / iPad (Safari):** tippe auf **Teilen** → **Zum Home-Bildschirm**.
- **Andere Browser:** suche im Menü nach *Installieren* oder *Zum
  Home-Bildschirm hinzufügen*.

Sobald sie installiert ist, starte sie über deinen Home-Bildschirm oder
deine App-Liste. Sie öffnet sich sofort, auch ohne Internetverbindung.

### 2.6 Was die Web-App nicht kann

Die Web-App hält deine Arbeit in der aktuellen Sitzung: Sie wertet
Ausdrücke aus, zeichnet ihre Graphen (Abschnitt 2.4) und führt einen
Verlauf. Die Befehle **save**, **save script** und **language**
funktionieren in der Desktop-, Befehlszeilen- und Terminal-Version
(Kapitel 3, 4 und 5). In der Web-App antworten sie mit einem Hinweis,
dass Speichern dort funktioniert. Was du zuletzt getan hast, bleibt
erhalten - Verlauf, Variablen, Funktionen und die letzte Antwort
überstehen das Schließen der App und liegen nur in diesem Browser.

## 3. Die Desktop-App

Die Desktop-App ist ein normales Fenster um dieselbe Web-App herum. Alles
aus Kapitel 2 gilt; der Unterschied liegt nur darin, wie du sie
installierst und startest.

### 3.1 Installieren

Lade von der epher-Website einen Installer für dein System herunter:

- **Windows:** führe `epher-windows-x86_64.exe` aus. Der Installer legt
  `epher` in deinen PATH. Öffne ein neues CMD- oder PowerShell-Fenster
  und `epher "2 + 2"` funktioniert. Da der Build nicht signiert ist, wähle
  beim ersten Start *Weitere Informationen* → *Trotzdem ausführen*.
- **macOS:** öffne `epher-macos-aarch64.dmg` und ziehe epher in Programme.
  Da der Build nicht signiert ist, blockiert macOS den ersten Start
  eventuell: erlaube die App über *Trotzdem öffnen* in den
  Systemeinstellungen → *Datenschutz & Sicherheit*.
- **Linux (Debian/Ubuntu):** das Paket `.deb`

```sh
sudo apt install ./epher-linux-x86_64.deb
```

- **Linux (Fedora/RHEL):** das Paket `.rpm`

```sh
sudo dnf install ./epher-linux-x86_64.rpm
```

- **Linux (jede Distribution, auch Arch):** das AppImage. Mach es
  ausführbar und starte es:

```sh
chmod +x epher-linux-x86_64.AppImage
./epher-linux-x86_64.AppImage
```

**Oder aus einem Repository oder Store installieren**: Updates kommen
dann mit deinem Paketmanager. Unter Debian/Ubuntu:

```sh
curl -fsSL https://epher.org/apt/KEY.gpg | sudo tee /etc/apt/keyrings/epher.gpg >/dev/null
curl -fsSL https://epher.org/epher.sources | sudo tee /etc/apt/sources.list.d/epher.sources >/dev/null
sudo apt update && sudo apt install epher
```

Unter Fedora:

```sh
curl -fsSL https://epher.org/epher.repo | sudo tee /etc/yum.repos.d/epher.repo >/dev/null
sudo dnf install epher
```

ARM64-Builds von `.deb`, `.rpm` und AppImage findest du auf der Download-Seite.

Jeder Installer enthält *ganz* epher: die Desktop-App, die Befehlszeile
(Kapitel 4) und die Terminal-Oberfläche (Kapitel 5), als den einzigen
Befehl `epher`. Unter Linux legt das Paket `epher` in `/usr/bin` ab.

### 3.2 Verwenden

Starte epher wie jede andere Anwendung. Du bekommst ein Fenster mit
derselben Oberfläche wie die Web-App: tippe einen Ausdruck, drücke
**Enter** oder klicke auf **=**, und lies das Ergebnis. Graphen zeichnen
funktioniert auch hier. `graph x ^ 2` zeichnet im Fenster (Kapitel 2.4).
Das Fenster lässt sich frei skalieren. Die Menüleiste enthält
**Help → In-app user guide**, dasselbe Handbuch wie diese Seite, mit antippbaren
Beispielen.

Du kannst es auch aus einem Terminal öffnen: ein bloßes `epher` (oder
`epher gui`) startet die Desktop-App. Verwende unter macOS den Button
**Install the epher command** in der App, um `epher` in den PATH deines
Terminals zu legen.

### 3.3 Speicherung: ein Speicher, gemeinsam mit CLI und TUI

Die Desktop-App teilt ihren Speicher mit der Befehlszeilen- und der
Terminal-Version. Funktionen, Konstanten, Skripte, Verlauf und die
Sprachpräferenz leben an einem Ort, `~/.epher` auf deinem Computer (oder
`EPHER_STORE_DIR`, Kapitel 4.6), und alles, was in einer Version
gespeichert wurde, ist in den anderen verfügbar:

```text
def area(w, h) = w * h
save area
```

Definiere `area` in der Desktop-App, speichere sie mit `save`, schließe
das Fenster. Dann öffne die CLI und `area(3, 4)` funktioniert einfach.
Andersherum geht es auch: Funktionen und Skripte, die du in der CLI oder
TUI gespeichert hast, sind beim Öffnen des Desktop-Fensters schon da,
einschließlich Variablen, die gespeicherte Skripte gesetzt haben. Die
Befehle `save`, `save script` und `language` aus Kapitel 4 funktionieren
hier genau gleich.

Befehle, die du in der CLI, der REPL, der TUI oder der Desktop-App
eingibst, landen alle im selben Verlauf, und die Sitzung wandert mit:
Variablen, die du zuweist, und der `ans`-Wert folgen dir von einer
Version zur nächsten. Der gemeinsame Speicher ist live: Wenn zwei
Versionen gleichzeitig geöffnet sind, erscheint eine Änderung in der
einen sofort in der anderen (die Desktop-App und die TUI beobachten den
Speicher und aktualisieren sich von selbst).

> Die Web-App im Browser ist die eine Version, die diesen Speicher nicht
> nutzt. Sie behält jede Sitzung für sich (Kapitel 2.6).

## 4. Die Befehlszeile (CLI)

Die CLI ist die Textseite desselben `epher`-Programms wie die Desktop-App.
Sie hat drei Modi: einmalige Auswertung, gepipete Skripte und eine
interaktive Sitzung für längere Arbeit.

Für Hilfe zu jeder Zeit führe `epher --help` aus (alle Befehle, mit
Beispielen) oder `epher help` (das vollständige Handbuch; bei
Linux-Paketen ist das die Seite `man epher`).

Jedes Installationspaket bringt die ganze Skriptsammlung mit - dieselben
Skripte, die die Skripte-Seite der Website durchsucht - und installiert
sie neben dem Programm. Die kopierbaren Terminal-Befehle auf der Website,
im README der Skripte und hier unten zeigen alle auf diesen
installierten Ordner, sie funktionieren also, sobald epher installiert
ist:

```sh
# Debian, Ubuntu, Fedora (deb, rpm)
epher /usr/lib/epher/scripts/astronomy/moon/full-moons.epher

# Windows (PowerShell)
epher "$env:LOCALAPPDATA\epher\scripts\astronomy\moon\full-moons.epher"

# macOS
epher /Applications/epher.app/Contents/Resources/scripts/astronomy/moon/full-moons.epher
```

### 4.1 Einmalige Berechnungen

Gib den Ausdruck als Argument an:

```sh
epher "2 + 3 * 4"
```

```text
14
```

Du kannst alles aus Kapitel 1 machen, das ein einzelner Ausdruck ist:

```sh
epher "if 3 > 2 then 10 else 20"
```

```text
10
```

Ein Ausdruck, der mit einem Minuszeichen beginnt, funktioniert direkt:

```sh
epher "-2 + 5"
```

```text
3
```

Der Einmal-Modus ist für Skripte, von einem einzelnen Ausdruck bis zu
einem ganzen Programm. Der Wert jeder Anweisung wird in einer eigenen
Zeile ausgegeben:

```sh
epher "x = 10; x + 5"
```

```text
10
15
```

Anweisungen, verbunden mit Zeilenumbrüchen, funktionieren im Argument
genauso. Alles aus Kapitel 1 ist verfügbar: Variablen, Funktionen,
Schleifen, alles. Die Zeilen teilen eine Sitzung, wie ein gepipetes
Skript (Abschnitt 4.2).

### 4.2 Gepipete Skripte

`epher -` liest Ausdrücke aus der Standardeingabe, Zeile für Zeile, so
wie Skriptsprachen in Pipelines verwendet werden:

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

Alles aus Kapitel 1 funktioniert, und die Zeilen teilen eine Sitzung:
Eine Funktion, die in einer frühen Zeile definiert wurde, ist später
verfügbar, und `save` schreibt wie immer in denselben Speicher. Fehler
werden ausgegeben und das Skript läuft weiter. Eine Zeile kann mehrere
Anweisungen mit `;` verbinden. Zeilenumbrüche und `;` bedeuten überall
in epher dasselbe.


Eine Datei funktioniert genauso: `epher plots/sine.epher` führt jede Zeile der Datei der Reihe nach aus und druckt jedes Ergebnis. Das Argument gilt als Datei, wenn es eine vorhandene Datei benennt und einen `.`, `/` oder `\` enthält - `epher x` wertet also weiterhin den Namen `x` aus. Gib Skriptdateien den Dateityp `.epher`: Das ist die Art Datei, die die epher-Editor-Erweiterung mit live Antworten öffnet (Kapitel 6), und jedes Skript, das mit epher kommt, benutzt sie.
### 4.3 Die interaktive Sitzung (REPL)

Starte sie mit `epher repl`:

```sh
epher repl
```

> Ein bloßes `epher` ohne Argumente öffnet die Desktop-App (Kapitel 3).

epher zeigt seinen Prompt und wartet:

```text
epher>
```

Tippe nun irgendetwas aus Kapitel 1, eine Zeile nach der anderen.
Variablen behalten ihre Werte zwischen den Zeilen:

```text
epher> x = 5
= 5
epher> x ^ 2
= 25
```

Der Prompt bearbeitet wie eine Shell: Die Pfeile links und rechts
bewegen sich in der Zeile, hinauf und hinunter gehen durch frühere
Zeilen (die Sitzungen teilen eine Geschichte, Zeilen von gestern sind
ein Tastendruck auf ↑ entfernt, jede Zeile kommt als der Ausdruck zurück,
den du getippt hast, bereit zum Bearbeiten und erneuten Ausführen), Strg-C
verlässt die aktuelle Zeile für einen frischen Prompt, Strg-L leert den
Verlauf, und Strg-D beendet die Sitzung.

Der Befehl `table` (Abschnitt 2.4.2) druckt auch hier eine Wertetabelle:

```text
epher> table x ^ 2 from -2 to 2 points 5
         x           y
        -2           4
        -1           1
         0           0
         1           1
         2           4
```

Auch `graph`-Zeilen funktionieren hier: Die Kurven sammeln sich über die
Zeilen, und `graph save plot.svg` schreibt dasselbe SVG-Bild, das die
Schaltfläche **SVG kopieren** der Web-App liefert. `graph3d
save datei.svg` speichert eine 3D-Fläche auf dieselbe Weise. Dieselben
graph-Zeilen gelten auch in Einzeilern und gepipeten Skripten:
`epher "graph sin(x); graph save plot.svg"` ist ein fertiger Plot in
einem Befehl.

Jede Antwort wird als `= result` angezeigt. Zum Verlassen tippe `quit`
(oder `exit`):

```text
epher> quit
```

Dein Verlauf wird gemerkt: Wenn du das nächste Mal `epher repl` ausführst,
sind die Zeilen der vorherigen Sitzung noch da. `clear history` leert ihn
(Strg-L tut dasselbe), ohne deine gespeicherten Funktionen, Konstanten oder
Variablen anzufassen.


Der Befehl `load` führt ein Skript aus - einen Dateipfad oder den Namen eines mit `save script` gespeicherten Skripts - Zeile für Zeile, genau als hättest du es eingetippt:

```text
epher> load plots/sine.epher
epher> load my_setup
```
### 4.4 Funktionen, Konstanten und Skripte speichern

Definiere eine Funktion und speichere sie dann:

```text
epher> def fib(n) = if n <= 1 then n else fib(n - 1) + fib(n - 2)
epher> save fib
saved fib
```

Der Befehl `save fib` legt die Funktion auf der Festplatte ab. Wenn du die
Sitzung das nächste Mal startest, ist `fib` bereits definiert:

```text
epher> fib(10)
= 55
```

Konstanten speichern sich genauso. `save` auf den Namen der Konstante:

```text
epher> const tax = 0.2
epher> save tax
saved tax
```

Um ein ganzes Skript zu speichern (die letzte Zeile, die du getippt
hast), verwende `save script`:

```text
epher> x = 0; while x < 5 do x = x + 1; x
= 5
epher> save script count_to_five
saved script count_to_five
```

Gespeicherte Skripte laufen beim Start von epher automatisch, sodass
alles, was sie definieren, für dich bereitsteht.


Du kannst ein gespeichertes Skript auch bei Bedarf mit `load count_to_five` laden, es als einfache Datei behalten und `load count_to_five.epher` ausführen; `epher count_to_five.epher` startet es direkt von der Kommandozeile (Abschnitt 4.2).
### 4.5 Die Sprache der Oberfläche ändern

Die Sprache der Oberfläche wird aus den Sprachen gewählt, die du auf
deinem Gerät eingestellt hast. Um sie zu überschreiben, tippe `language`,
gefolgt von einer dieser: `en`, `zh-CN`, `hi`, `es`, `fr`, `ar`, `de`,
`pt`:

```text
epher> language fr
language set to fr
```

Die Wahl wird für das nächste Mal gemerkt. Hinweis: Die Sprache, die du
*tippst*, die Ausdruckssprache, ist immer dieselbe, egal welche Sprache
die Oberfläche hat.

### 4.6 Wo deine Daten leben

Funktionen, Skripte, Verlauf und deine Sprachwahl werden in einem Ordner
auf deinem Computer gespeichert:

```text
~/.epher
```

Lösche diesen Ordner, um ganz von vorn zu beginnen. Um einen anderen Ort
zu verwenden, setze die Umgebungsvariable `EPHER_STORE_DIR`, bevor du
epher startest:

```sh
EPHER_STORE_DIR=/tmp/my-epher epher repl
```

## 5. Die Terminal-Oberfläche (TUI)

Die TUI ist eine Vollbild-Version der interaktiven Sitzung, in deinem
Terminal. Sie ist Teil desselben `epher`-Programms. Starte sie mit:

```sh
epher tui
```

### 5.1 Der Bildschirm

Der Bildschirm ist in Panels unterteilt:

- **Ausdruck**: das Eingabefeld (oben). Shift+Enter beginnt eine neue
  Zeile; die Pfeiltasten oder ein Mausklick bewegen den Cursor im Text.
- Das aktuelle **Ergebnis** direkt darunter.
- **Verlauf**: jede Zeile, die du eingegeben hast, mit ihrer Antwort.
- **Graph**: die Zeichnung aus dem Befehl `graph` (unten).
- Eine Hinweiszeile zeigt die Tastenkürzel.

### 5.2 Tasten

| Taste | Aktion |
|---|---|
| Tippen | am Cursor zum Ausdruck hinzufügen |
| **Enter** | das ganze Skript auswerten (eine mehrzeilige Eingabe läuft als ein Verlaufseintrag) |
| **Shift+Enter** | eine neue Zeile beginnen |
| **← → ↑ ↓** | den Cursor im Text bewegen; bei leerer Eingabe ruft **↓** die neueste Verlaufszeile zurück und **↑ ↓** durchlaufen dann die Liste (die hervorgehobene Zeile zeigt, wo du bist; **↑** vom neuesten Eintrag leert die Eingabe) |
| **Esc** | die Eingabezeile leeren |
| **F1** | die Funktion unter dem Cursor beschreiben (in der Ergebniszeile) |
| **Ctrl+C** | beenden |
| **q** | beenden (wenn die Eingabe leer ist) |
| **← →** / **Umschalt+↑ ↓** | die 3D-Ansicht drehen (wenn die Eingabe leer ist) |
| **Space** | die Animation starten/stoppen (wenn die Eingabe leer ist) |
| **F9** | die Menüs öffnen (Datei, Bearbeiten, Graph, Einstellungen, Hilfe) |
| **Tab** | das immer sichtbare Tastenfeld fokussieren (bzw. den Verlauf, vom Tastenfeld aus); Gruppen wechseln (**Esc** zurück zum Tippen) |
| **Maus** | Menüs und Menüeinträge anklicken, Tastenfeld-Zellen und Bank-Registerkarten, Verlaufszeilen (lädt den Ausdruck); im Grafikfeld ziehen, um zu drehen (3D) bzw. zu verschieben (2D), das Rad zoomt, ein Doppelklick setzt die Ansicht zurück |
| **Ctrl+L** | den Verlauf leeren |

Das Menü **Hilfe** öffnet das eingebaute Handbuch, die Tastenfeld-Hilfe und einen Konstanten-Browser: die Konstanten in Gruppen, die Pfeile wählen eine Zeile, **Enter** fügt ihren Namen in den Ausdruck am Cursor ein, **Esc** schließt.

Die Gruppen des Tastenfelds enthalten jede Funktion, jede Konstante und
jeden Befehl der Sprache, in der Reihenfolge der Web-Tabs: **trig**, **fn**,
**num**, **data**, **dist**, **fin**, **0x**, **var** und **astro**
(die Zifferngruppe heißt **123**). Die 0x-Gruppe enthält die exakten und Basis-Umwandlungen
(`frac`, `dec`, `big`, `bin`, `oct`, `hex`) und die Fakultät `!`. Die
Pfeiltasten bewegen die Markierung, **Enter** fügt das Token ein, und
**Tab** wechselt die Gruppen. Ein Operator am Anfang einer leeren Zeile (oder vom Tastenfeld eingefügt) setzt `ans` davor, die Zeile macht also mit dem letzten Ergebnis weiter.

Das Menü **Einstellungen** bietet dieselben Ergebnisdarstellungs-Optionen wie die Web-App (exakte Brüche, Notation, Tausendertrenner), neben den Zeilen für Design und Sprache.

### 5.3 Graphen zeichnen

Tippe `graph`, gefolgt von einem Ausdruck, und drücke **Enter**:

```epher
graph x ^ 2
```

epher tastet die Kurve von x = −10 bis x = 10 ab und zeichnet sie als
ASCII-Plot in das Panel Graph; die Legende über dem Plot benennt, was
gezeichnet wird.

`graph clear` leert den Plot, und das **Graph**-Menü macht dasselbe; das
**Help**-Menü öffnet dieses Handbuch in der TUI (Pfeiltasten scrollen,
**Esc** schließt). Das **Settings**-Menü kann die besonderen Punkte unter
dem Plot ausblenden.

Du kannst jeden Ausdruck zeichnen, auch deine eigenen Funktionen.
Definiere zuerst eine und zeichne sie dann:

```epher
def f(x) = x ^ 3
graph f(x)
```

Jede `graph`-Zeile fügt dem Plot eine Kurve hinzu, gezeichnet mit ihrem
eigenen Symbol (`o`, `x`, `+`, `*`); `graph clear` leert den Plot.
Dieselbe Grammatik wie in der Web-App gilt: ein Definitionsbereich
(`graph sin(x) from 0 to 2*pi`), parametrische Kurven
(`graph param 2*cos(t), 3*sin(t)`), Polarkurven
(`graph polar 1 + cos(theta)`) und Bereiche (`graph y < x ^ 2` schattiert
die Fläche unter der Kurve).

Punkte, an denen der Ausdruck keinen Wert hat (zum Beispiel die Division
durch null), werden einfach übersprungen und hinterlassen eine Lücke im
Plot. Nach jedem graph-Befehl listet die TUI die besonderen Punkte
(Nullstellen, Extrempunkte und Schnittpunkte) unter dem Plot auf. Der
Befehl `table` (Abschnitt 2.4.2) funktioniert auch hier.

`graph3d x ^ 2 - y ^ 2` zeichnet eine 3D-Fläche als ASCII-Drahtgitter.
Drehe sie mit ← → (und Umschalt+↑ ↓ für die Neigung), solange die
Eingabe leer ist, und drücke die Leertaste, um die Konstante eines
Schiebereglers zu animieren (Abschnitt 2.4.5). Die Hinweiszeile unten
zeigt die Dreh- und Leertasten-Hinweise nur, solange eine 3D-Fläche
oder eine animierbare Kurve angezeigt wird, und den Verlaufshinweis,
wenn die Eingabe leer ist und der Verlauf eine Zeile hat.

`graph save plot.svg` schreibt den aktuellen Plot als dasselbe SVG-Bild,
das die Schaltfläche **SVG kopieren** der Web-App liefert; `graph3d save
datei.svg` speichert das 3D-Gitter aus dem Blickwinkel, den du gerade
siehst.

### 5.4 Speichern und Persistenz

Die TUI teilt ihren Speicher mit der CLI: alles, was in der einen
gespeichert ist, ist in der anderen verfügbar. Funktionen, Skripte,
Verlauf und die Sprachpräferenz leben in `~/.epher` (Kapitel 4.6), und
dieselben Befehle `save`, `save script` und `language` funktionieren hier.

## 6. In deinem Editor und in deinen Notizen

Die epher-Erweiterung bringt die Sprache in den Editor, in dem du ohnehin schreibst: VS Code, VSCodium, Cursor, die JetBrains-IDEs, Visual Studio, Neovim, Vim, Emacs, Sublime Text, Zed, Eclipse und die Notiz-App Obsidian. Du schreibst ein Skript in eine Datei, und die Antwort jeder Anweisung erscheint daneben, während du tippst. Es gibt kein epher zu installieren und nichts, was du vorher drücken müsstest: Der Editor ist der Taschenrechner.

### 6.1 Was es ist

Installiere die Erweiterung (nächster Abschnitt) und öffne eine Datei, deren Name auf `.epher` endet, zum Beispiel `triangle.epher`. Diese Endung ist der *Dateityp*, und daran erkennt der Editor, dass die Datei epher ist. Tippe irgendetwas aus Kapitel 1, Zeile für Zeile, und die Antworten erscheinen im Lauf:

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


epher schreibt jede dieser drei Antworten ans Ende ihrer eigenen Zeile: `= 3` nach der ersten, `= 4` nach der zweiten, `= 5` nach der dritten. Fünf Dinge arbeiten beim Tippen:

- **Antworten neben den Zeilen.** Der Wert jeder Anweisung steht am Ende der Zeile, die ihn erzeugt hat, und ändert sich, sobald sich die Zeile ändert.
- **Fehler unterstrichen.** Ein Syntaxfehler wird genau am Token unterstrichen, und eine falsche Rechnung zeigt dieselbe Meldung wie der Taschenrechner (Abschnitt 1.16).
- **Signatur beim Daraufzeigen.** Ruh auf einem Namen, um zu sehen, was er erwartet: Eine eingebaute Funktion oder Konstante zeigt ihre Signatur und eine kurze Beschreibung, deine eigene Funktion zeigt ihre Definition, deine eigene Konstante ihren aktuellen Wert.
- **Vervollständigung und Bausteine.** Während du einen Namen tippst, bietet eine Liste die eingebauten Funktionen und Konstanten, deine eigenen Definitionen, die Schlüsselwörter und Bausteine für die üblichen Formen: `def`, `for`, `if`, `while`, `solve`, eine Liste, eine Matrix.
- **Einheiten als Einheiten gefärbt.** In `2 m` ist das `m` eine Einheit, keine Variable, und es wird auch so gefärbt.

### 6.2 Installation

Installiere die Erweiterung für deinen Editor so, wie du jede Erweiterung installierst. Nach der Herkunft der Engine fallen die Editoren in drei Gruppen:

| Editoren | Was du installierst | Danach |
|---|---|---|
| VS Code, VSCodium, Cursor, Visual Studio, Obsidian | Die Erweiterung oder das Plugin, aus ihrem Markt oder Verzeichnis | Nichts: Die Engine steckt in der Erweiterung und funktioniert offline |
| JetBrains-IDEs, Sublime Text, Zed | Die Erweiterung, so wie dein Editor Erweiterungen installiert | Die Erweiterung lädt den Sprachserver einmal herunter, wenn du zuerst eine epher-Datei öffnest; danach ist alles lokal |
| Neovim, Vim, Emacs, Eclipse | Den Sprachserver `epher-lsp`, einmal, danach die fertige Konfiguration | Diagnosen, Antworten, Hover und Vervollständigung folgen |

Der *Sprachserver* ist das kleine Programm, das epher versteht; die Erweiterung ist sein Fenster im Editor. Die Schritt-für-Schritt-Anleitungen für jeden Editor, in jeder Sprache, stehen auf der IDE-Seite der Website:

```text
https://epher.org/ide.html
```


### 6.3 Eine Skriptdatei schreiben

Eine `.epher`-Datei ist ein Skript (Abschnitt 1.13): Ihre Anweisungen laufen eine nach der anderen von oben, und Zeilenumbrüche und `;` bedeuten dasselbe wie im Taschenrechner. Drei Dinge sind anders als im Eingabefeld des Taschenrechners.

**Die ganze Datei ist ein Skript und läuft bei jeder Änderung neu.** Füge eine Zeile hinzu, und jede Antwort in der Datei aktualisiert sich, weil epher die Datei von oben neu ausführt. Ein Name, der in Zeile 3 definiert wird, ist in Zeile 30 bekannt, und nie vor Zeile 3:

```epher
def hyp(a, b) = sqrt(a ^ 2 + b ^ 2)
hyp(3, 4)
hyp(5, 12)
```

```text
5
13
```


**Eine Datei ist in sich geschlossen.** Sie beginnt mit einem blatten Blatt: Die Funktionen, Konstanten und Variablen, die du im Taschenrechner gespeichert hast, sind nicht darin, und nichts, was du in eine Datei tippst, wird im Taschenrechner gespeichert (Abschnitt 6.6 sagt warum). Alles, was eine Datei braucht, muss sie selbst definieren.

**Kommentare und Layout gehören dir.** Notiere, wie Abschnitt 1.13 es zeigt: mit `//` oder `#` bis zum Zeilenende oder mit `/* ... */` um einen Block, der über mehrere Zeilen gehen darf. Ein `do ... end`-Rumpf darf ebenfalls über mehrere Zeilen gehen, und du darfst ihn einrücken, wie du magst: epher liest die Struktur, nicht die Leerzeichen.

### 6.4 Das ganze Skript ausführen

Die Antwort neben einer Zeile ist kurz: ein Wert. Eine lange Antwort, eine Tabelle, ein Graph oder das ganze Protokoll gehören in den **Ergebnisbereich**, und der Bereich öffnet sich, wenn du das Skript ausführst. Führe einen Tilgungsplan wie den aus Abschnitt 1.31 aus, und eine Liste von sieben Salden landet neben einer einzigen Zeile:

```epher
// a 1,000 loan at 1% a month over a year: the balance after each payment
for k in 0 to 6 do amort(1000, 0.01, 12, k)
```

```text
{1000, 921.151211322, 841.513934757, 761.080285426, 679.842299602, 597.791933919, 514.92106458}
```


Ausführen ist in jedem Editor ein einziger Befehl:

| Editoren | So führst du aus |
|---|---|
| VS Code, VSCodium, Cursor | **Run script** über der ersten Zeile (das Play-Symbol), **Strg+Enter** (**Cmd+Enter** unter macOS), **F5** oder die Befehlspalette |
| JetBrains-IDEs, Visual Studio | Das Menü **Tools**, dann **Run Epher Script** |
| Neovim, Vim | `:EpherRun` |
| Emacs, Sublime Text | `C-c C-c` in Emacs; **LSP-epher: Run Script** in der Befehlspalette von Sublime Text |
| Zed | Die Aufgabe `epher: run current file`; sie braucht den Befehl `epher` (Kapitel 4) auf deinem PATH |
| Eclipse | Noch kein Ausführungsbefehl; die Antworten neben den Zeilen funktionieren trotzdem |

Der Bereich zeigt das Protokoll so, wie der Ergebnisbereich des Taschenrechners es zeigt (Kapitel 2.2): Setup-Zeilen gedimmt, die Antwort betont, Matrizen als Gitter und jeder Fehler in der Zeile, die ihn verursacht hat. Wähle ein Ergebnis, um zu seiner Zeile zu springen. Jeder Graph, den das Skript zeichnet, wird im Bereich als Bild gezeichnet: Kurven, 3D-Flächen, Datendiagramme und das Sonnensystem. In VS Code, den JetBrains-IDEs und Visual Studio werden die Graphen im Bereich gezeichnet; in Neovim, Vim, Emacs und Sublime Text wird jeder Graph als SVG-Datei geschrieben und mit dem Bildbetrachter deines Systems geöffnet.

F5 in VS Code ist nur ein weiterer Weg auszuführen: epher hat nichts zum Anhalten oder schrittweisen Durchlaufen, also gibt es keine Haltepunkte.

### 6.5 epher-Codeblöcke in Markdown-Notizen

Markdown ist das Klartextformat von README-Dateien, Wikis und Notiz-Apps wie Obsidian: eine `.md`-Datei. In Markdown markierst du einen Block als Code mit einem *Codezaun* (fence), drei Backticks in einer eigenen Zeile davor und danach, und das Wort nach dem ersten Zaun nennt die Sprache. Ein *epher-Codeblock* ist ein Zaun, dessen Wort `epher` ist, und im Editor bekommt er alles, was eine `.epher`-Datei bekommt, mitten in der Notiz:

````markdown
# A note on circles

The area of a circle of radius 3:

```epher
pi * 3 ^ 2
```
````


Der Block wird wie epher gefärbt, ein Fehler wird an seinem Token unterstrichen, und `= 28.2743338823` erscheint am Ende der Zeile.

**Alle epher-Codeblöcke einer Datei sind ein einziges Skript.** epher liest sie der Reihe nach von oben, als wäre der Fließtext nicht da. Ein späterer Block kann also einen Namen verwenden, den ein früherer Block definiert hat, und so fließt eine Notiz:

````markdown
```epher
radius = 5
```

The circumference is two pi times the radius:

```epher
2 * pi * radius
```
````


Der erste Block zeigt `= 5`, der zweite `= 31.4159265359`.

**Eine Notiz ausführen.** Führe die Datei aus, wie du ein Skript ausführst (voriger Abschnitt). Jeder Block läuft, der Reihe nach, und der Ergebnisbereich führt jede Antwort mit der Zeile der Notiz auf, aus der sie stammt; ein Fehler zeigt also auf die Zeile, die ihn verursacht hat.

Epher-Codeblöcke funktionieren, sobald du die Datei in VS Code, VSCodium, Cursor, den JetBrains-IDEs, Visual Studio, Neovim und Eclipse öffnest. In Vim, Sublime Text und Emacs schaltest du Markdown zuerst frei (eine Zeile; die IDE-Seite zeigt sie). Zed kann die Sprache nicht an Markdown-Dateien anhängen, dort bleiben die Blöcke also gewöhnliche Codeblöcke.

**Obsidian.** Die Notiz-App Obsidian hat ein eigenes epher-Plugin, und es braucht gar keinen Ausführungsbefehl. In der Leseansicht zeigt jeder epher-Codeblock seine Werte neben seinen Anweisungen und zeichnet seine Graphen unter die Zeile, die sie erzeugt hat, und ein Fehler zeigt auf seine Zeile. Das funktioniert auch auf Telefonen und Tablets, weil die Engine im Plugin steckt. Installiere es aus den Community-Plugins von Obsidian: suche nach epher.

### 6.6 Was der Editor nicht tut

- **Er sieht deine gespeicherte Arbeit nicht.** Jede Datei und jede Notiz beginnt mit einem blatten Blatt: Die Funktionen, Konstanten und Skripte, die du im Taschenrechner gespeichert hast (Kapitel 3 bis 5), sind im Editor nicht verfügbar. Und nichts geht in die andere Richtung: `save`, `save script`, `language` und `theme`, in eine Datei getippt, werden ohne Meldung übersprungen, und ein Lauf landet nicht im Verlauf des Taschenrechners. Alles, was ein Skript braucht, muss es selbst definieren; dann läuft es im Editor, im Taschenrechner und von der Befehlszeile gleich.
- **Er läuft ein Skript nicht Schritt für Schritt ab.** Es gibt keine Haltepunkte, weil es nichts Anzuhaltendes gibt.
- **Eine Notiz läuft als Ganzes.** Es gibt keine Möglichkeit, einen einzelnen Codeblock allein auszuführen, und `epher note.md` führt die Blöcke nicht von der Befehlszeile aus.
- **Zed hat keine Markdown-Funktionen.** Epher-Codeblöcke in einer Notiz sind dort gewöhnliche Codeblöcke, und eine `.epher`-Datei auszuführen benutzt den Befehl `epher`, den Zeds Ausführungsaufgabe auf deinem PATH braucht.

## 7. Deine Daten und Privatsphäre

- Das **installierte epher-Programm** (Desktop-App, CLI und TUI)
  speichert Funktionen, Skripte, Verlauf und die Sprachwahl lokal in
  `~/.epher` (oder `EPHER_STORE_DIR`). Nichts verlässt deinen Computer.
- Die **Web-App** behält nichts auf der Festplatte: Der Verlauf dauert
  nur, solange die Seite offen ist. Die Web-App kann offline arbeiten,
  weil die Seite selbst von deinem Browser gespeichert wird.
- Die **Editor-Erweiterung und das Obsidian-Plugin** rechnen auf deinem
  Gerät und senden nichts. Die JetBrains-IDEs, Sublime Text und Zed laden den
  Sprachserver einmal herunter, wenn du zuerst eine epher-Datei öffnest, aus
  den epher-Releases auf GitHub; danach ist alles lokal. Die übrigen tragen
  die Engine in der Erweiterung oder benutzen den Server, den du selbst
  installiert hast.

Alle sechs Versionen führen die Berechnung vollständig auf deinem Gerät
aus. Nichts wird irgendwohin gesendet.

