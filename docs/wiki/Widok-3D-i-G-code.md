🌐 [English](3D-View-and-G-code) · **Polski** · [简体中文](3D-View-and-G-code-ZH) · [한국어](3D-View-and-G-code-KO)

# Widok 3D i G-code

## Ścieżki
Z kształtów, warstw, frezów i urządzenia program tworzy ruchy maszyny. Współrzędne są współrzędnymi obszaru roboczego: X w prawo, Y od ciebie (rysunek jest odwracany, bo edytor liczy Y w dół), Z = 0 na wierzchu materiału i ujemne pod nim (albo, po **Ustawieniach projektu** z **Z liczone od spodu materiału**, wysokość nad jego spodem).

* **Profile** idą wokół kształtu w odległości promienia freza, przejściami w dół do głębokości warstwy; kolejne przejście następuje bez podnoszenia freza.
* **Kieszenie** są wybierane pierścieniami od obrysu do środka, co rozstaw przejść, albo rastrem (zob. [Warstwy i operacje](Warstwy-i-operacje)).
* **Podążanie za linią** (Follow the line) idzie wzdłuż linii i z powrotem, przejście po przejściu.
* **Wiertło** (Drill) wierci porcjami o głębokość przejścia i wychodzi na powierzchnię między nimi.
* Między cięciami frez wznosi się na **bezpieczną wysokość** i porusza się tam z prędkością ruchów nad materiałem, potem schodzi szybko na 1 mm nad powierzchnię i wchodzi z posuwem wcięcia.

**Ścieżki** (Toolpaths, zielony przycisk na pasku nad obszarem roboczym) rysują cięcia na rysunku kolorem ich warstwy, a ruchy nad materiałem szaroniebiesko; ponowne naciśnięcie je ukrywa. Ścieżki idą za każdą zmianą rysunku.

## Podgląd
**Podgląd…** (Preview…, przycisk nad obszarem roboczym) albo **Frezowanie → Widok 3D zadania…** (Ctrl+Shift+P) otwiera kartę **Podgląd** z tytułem *Podgląd: nazwa projektu*. To karta obszaru roboczego jak rysunki: przeciągnij ją do innego panelu albo kliknij ją prawym przyciskiem i wybierz **Otwórz w osobnym oknie** (**Wróć do głównego okna** ją odkłada). Jej krzyżyk ją zamyka. Podgląd dotyczy aktywnego rysunku. Podgląd powstaje, gdy otwierasz jego kartę, przechodzisz na nią albo ją klikasz, a nie podczas pracy nad projektem. Gdy podgląd jest w panelu obok rysunku, wiersz nad obrazem mówi, że projekt się od tego czasu zmienił, a zielony guzik **Odśwież** na jego prawym końcu (albo kliknięcie karty) tworzy go od nowa.

Pokazuje tylko obszar zadania, **o 10 % większy niż zadanie** w każdym kierunku, jako blok wybranego materiału o jego grubości.

![Widok 3D](https://raw.githubusercontent.com/michalsarna/MillCreator/main/docs/screenshots/16-3d-view.png)

| Element | Co robi |
|---|---|
| **3D** / **Z góry** (From above) | obraz 3D albo plan zadania widziany prosto z góry (nie da się go obracać) |
| Pasek powiększenia w lewym dolnym rogu (przybliż, oddal, **Resetuj widok**, **Dopasuj do wszystkich obiektów**) albo dwuklik | powiększenie; powrót do pierwszego widoku dopasowanego do obszaru roboczego; dopasowanie do wszystkich obiektów |
| **Materiał**, **Cięcia**, **Ruchy na bezpiecznej wysokości** | pokazują lub ukrywają każdą część; niebieska ramka to bezpieczna wysokość |
| **Kolor materiału** | kolor materiału w widoku, bez zmiany materiału projektu (**Automatyczny** wraca do jego własnego koloru; zapamiętywany z ustawieniami widoku) |
| **Projekt na materiale** | kształty rysunku na wierzchu materiału, w kolorze ich warstwy (tylko pokazywane warstwy); na początku wyłączone |
| ikona pobierania | **Eksportuj sfrezowany element jako STL…** (zob. niżej) |
| przeciąganie lewym przyciskiem | obraca widok |
| przeciąganie prawym lub środkowym | przesuwa obraz |
| kółko myszy | powiększa |
| animacja | **Z powrotem na początek**, **Odtwarzaj** / **Pauza**, suwak, **Szybkość animacji** (od 0,25× do 25×) i **Powtarzaj**; zadanie jest pokazane do suwaka, z zaznaczonym frezem |

![Projekt na materiale, z wyłączonymi cięciami i ruchami na bezpiecznej wysokości](https://raw.githubusercontent.com/michalsarna/MillCreator/main/docs/screenshots/16-3d-view-project.png)

**Materiał** to materiał tak, jak jest frezowany: rowki po frezach są wyżłobione w jego wierzchu do miejsca, do którego doszedł suwak, z prawdziwym kształtem każdego freza (frez V poszerza się z głębokością). **Cięcia** dokładają nad nim ścieżki freza, kolorem ich warstwy. Pod przyciskami: **Czas** do suwaka i całkowity, długość cięć z szacunkiem czasu oraz ostrzeżenia zadania (warstwa bez freza, głębiej niż materiał albo skok maszyny, obroty poza zakresem, poza obszarem roboczym, linia za mała dla freza…).

![Obrócony widok](https://raw.githubusercontent.com/michalsarna/MillCreator/main/docs/screenshots/17-3d-view-turned.png)

Wyżłobiony blok to obraz na siatce (gęstszej dla małego zadania), a czas to szacunek z posuwów: z przyspieszeniami urządzenia (strona **Machine**) uwzględnia rozpędzanie i hamowanie każdego ruchu, wolniejsze narożniki i krótkie planowanie naprzód GRBL (15 ruchów), a maszyna staje tam, gdzie zmienia się warstwa; bez nich to długość przy posuwie. Podgląd G-code liczy czas pliku tak samo, dla urządzenia.

**Eksportuj sfrezowany element jako STL…** zapisuje materiał z rowkami, do miejsca, do którego doszedł suwak (na końcu: całe zadanie), jako binarny model STL w milimetrach. **Frezowanie → Eksportuj relief jako STL…** to drugi eksport: sam relief obrazu.

**Przy przystawce obrotowej** (ustawienia urządzenia → Obrotowy, włączona) podgląd pokazuje przedmiot jako **walec** wzdłuż X: Y programu to droga dookoła jego powierzchni, więc rysunek jest nawinięty na walec, środkiem zadania do góry, a cięcia i ruchy na bezpiecznej wysokości idą po powierzchni. Cięcia schodzą w stronę osi. Obraz obejmuje cały obwód, więc zadanie wyższe niż obwód pokazuje to samo miejsce dwa razy (i program ostrzega). Sfrezowany element nie jest eksportowany jako STL przy przystawce obrotowej (byłaby to płaska płyta).

## Jak rysowany jest widok 3D

* **Blok lub słupek** (**Ustawienia projektu** z kilkoma ścianami) rysuje **karta graficzna**, gdy może, przez OpenGL: ten sam, którym rysowane jest okno programu, więc nie trzeba niczego doinstalowywać, a program startuje jak dotąd. Karta trzyma pełny obraz także podczas obracania widoku.
* **Program sam sprawdza kartę.** Stara karta, sterownik bez potrzebnego OpenGL, zdalny pulpit albo maszyna wirtualna: gdy cokolwiek zawiedzie (program karty, jej tekstury, obraz w jej pamięci), **od tej chwili widok rysuje procesor**, ten sam obraz, a **Opcje programu** mówią *Karta graficzna nie mogła narysować widoku 3D: rysuje go procesor.* Nic nie trzeba robić.
* **Ustawienia → Opcje programu → Rysuj widok 3D kartą graficzną** (na początku włączone) wyłącza kartę ręcznie; **Anuluj** przywraca opcję. Na komputerze, na którym karta sprawia kłopot, zanim jeszcze otworzy się okno, uruchom program ze zmienną środowiska `CREATOR_3D=cpu` (np. `CREATOR_3D=cpu millcreator`).
* **Procesor** rysuje ściany jako trójkąty z buforem głębokości, na wszystkich rdzeniach: mniej więcej dwa razy szybciej niż dawniej (promień przez każdy punkt obrazu) i bez fałszywych szczelin przy krawędziach cięć. Podczas obracania robi obraz grubszy, żeby nadążał za myszą, a ostry, gdy puścisz przycisk.
* **Jakość renderowania** w **Opcjach programu** (1 szybko … 5 ostro) ustala, jak dokładny jest obraz i siatka wyfrezowanego materiału.
* **Ściany są pamiętane**: zadania wszystkich ścian liczą się raz i zostają, gdy przełączasz ściany; liczą się od nowa tylko po zmianie projektu. Na projekcie testowym z sześcioma ścianami podgląd 3D trwa około 1 s zamiast około 4 s.
* Płaski arkusz i walec zadania z osią obrotową rysują się jak dotąd.
* **Mysz 3D** (3Dconnexion SpaceMouse i podobne) obraca, przesuwa i przybliża widok: zobacz [Urządzenia sterujące](Urzadzenia-sterujace#mysz-3d).

## G-code jako tekst: Podgląd G-code

**Podgląd G-code** (Preview G-code, obok **Zapisz G-code** nad obszarem roboczym) robi program projektu, przez włączone postprocesory, i pokazuje go **jako tekst w karcie** (*Podgląd G-code: nazwa.nc*), bez zapisywania pliku. To ten sam program, który zapisuje **Eksportuj G-code…**, zaczynający się od `(MillCreator: nazwa projektu)`. Projekt ma jedną taką kartę; ponowne naciśnięcie przycisku ją pokazuje.

* Tekst jest **pokolorowany** (słowa G i M, osie, prędkości i narzędzia, numery linii, komentarze) i **można go ręcznie edytować**. Karta z ręcznymi zmianami ma kropkę, a na jej pasku stoi *Zmieniony ręcznie*.
* **Zapisz G-code** w karcie zapisuje tekst taki, jaki jest, do pliku.
* **Wygeneruj ponownie** (Make again) robi go od nowa z projektu. Gdy są ręczne zmiany, pierwsze kliknięcie pyta **Stracić zmiany?**, a drugie go robi.
* **Analizuj** (Analyse) pokazuje ścieżki tekstu w analizie G-code.
* **Błędy maszyny:** linie, na które maszyna odpowiedziała błędem w zadaniu lub w sprawdzeniu (`$C`), są **czerwone**, a obok stoi kod błędu i jego znaczenie. Linia nad tekstem mówi, ile ich jest i która jest pierwsza; **Następny błąd** (Next error) pokazuje je po kolei, a **Usuń zaznaczenia** (Clear the marks) chowa je do następnego zadania. Linie są odnajdywane w tekście także wtedy, gdy długie ruchy zostały podzielone, prędkość wrzeciona przeskalowana albo zadanie wznowione od środka.
* **Numery wierszy i etapy:** po lewej stoją numery wierszy (tylko na ekranie, nigdy w pliku), a każdy kształt ma swoją nazwę (**Kształt 1**, **Kształt 2**…) obok swojego pierwszego wiersza. Lista **Etapy** po prawej ma małe okienko dla początku, strony A i B, każdej warstwy, elementu i kształtu, każdego zatrzymania (M0) i końca zadania: kliknięcie przenosi jego wiersz na górę tekstu. Etap pierwszego widocznego wiersza jest podświetlony.
* **Zwijanie, podgląd jednego kształtu, kolory i czcionka:** strzałka przy numerze wiersza, w którym zaczyna się blok (strona, element, warstwa, przejście, kształt, przejście kształtu), zwija blok do tego wiersza, a obok widać, ile wierszy ukrywa; kliknięcie tam rozwija go z powrotem. Prawy przycisk na etapie z listy zwija go lub rozwija, a **Podgląd** otwiera okienko z samym tym kształtem na materiale całej pracy, tak jakby tylko on miał być wykonany, z jego długością cięcia i czasem. Edytor ma kolory schematu kolorów; krój pisma (Noto Sans Mono, JetBrains Mono, IBM Plex Mono, Fira Mono) i rozmiar ustawia się w **Ustawienia → Opcje programu → Edytor G-code**, wspólnie dla wszystkich programów.
* **Zapisz i Anuluj:** w **Ustawienia → Opcje programu** krój i rozmiar czcionki są stosowane po zapisaniu lub zamknięciu okna; **Anuluj** na dole okna przywraca opcje sprzed jego otwarcia.
* **Obiekty poza obszarem roboczym:** praca składa się tylko z tego, co choć częściowo leży na obszarze roboczym. Przy otwarciu podglądu i pokazaniu G-code na dole okna pojawia się informacja, ile obiektów leży całkiem poza obszarem roboczym (albo poza obszarami roboczymi stron lub ścian) i nie wchodzi do pracy, oraz ile wychodzi poza jego krawędź (wchodzą do pracy, ale maszyna może nie sięgnąć do całości); × ją zamyka. Ptaszek *Nie pokazuj więcej w tej sesji* ukrywa ją dla tego projektu, aż zostanie otwarty ponownie. Przed startem pracy okno najpierw pyta: **Kontynuuj** (zielony) ją uruchamia, **Anuluj** (niebieski) nie; z zaznaczonym *Nie pokazuj więcej w tej sesji* **Kontynuuj** uruchamia też kolejne prace projektu bez pytania.
* Dopóki nie ma ręcznych zmian, tekst **sam idzie za projektem**, pół sekundy po ostatniej zmianie: gdy projekt jest zapisany, gdy zmienia się tekst karty **Opis** (notatki), gdy zmienia się ustawienie urządzenia (także jego własny G-code) i gdy postprocesor zostaje włączony lub wyłączony. Ręczne zmiany nigdy przez to nie przepadają; zmiany rysunku pojawiają się po następnym zapisie albo po **Podgląd G-code** lub **Wygeneruj ponownie**.
* Zamknięcie karty z ręcznymi zmianami pyta **Zapisać pracę przed zamknięciem?**: **Zapisz**, **Odrzuć** albo **Anuluj**.

Kartę można przenieść do innego panelu albo do osobnego okna, jak podgląd.

## Eksport G-code
**Zapisz G-code** (przycisk nad obszarem roboczym), **Frezowanie → Eksportuj G-code…** (Ctrl+E) albo **Plik → Eksportuj ▸ Eksportuj G-code…** pyta o plik (`nazwa.nc`; można wybrać `.gcode` i `.ngc`) i zapisuje program. Pasek stanu mówi, dokąd trafił, i powtarza ostrzeżenia zadania. Z **Ustawienia → Opcje widoku… → Podgląd G-code po zapisaniu** (domyślnie wyłączone) zapisany plik otwiera się potem w analizie G-code.

Plik jest w stylu GRBL:

* komentarze nagłówka `(MillCreator: nazwa)` i `(Device: nazwa)`, potem po jednym wierszu `(Note: …)` na każdy wiersz karty **Opis** projektu (nawiasy i średniki są zamieniane, żeby komentarz został cały; najwyżej 60 wierszy po 100 znaków);
* `G21 G90 G17`, słowo układu współrzędnych roboczych (`G54` … `G59`), gdy jest wybrany, i własny G-code urządzenia na początek;
* dla każdej warstwy komentarz `(Layer: nazwa)`; wrzeciono jako `M3 S…` i, gdy rusza, czekanie urządzenia `G4 P…`; `G0` dla ruchów nad materiałem i `G1` z posuwem dla zagłębiania i cięć;
* **komentarze, które mówią, gdzie co się zaczyna i kończy** (żeby plik dało się czytać, a przerwane zadanie znaleźć): `(Job: …)` z liczbą warstw, ruchów i długością cięcia; pod każdym `(Layer: nazwa)` jego część zadania i operacja, głębokość i jej kroki, posuwy, wrzeciono i frez; `(Contour 2 of 5 start: … mm round)` / `(Contour 2 end)`, `(Line …)`, `(Hole …)`, `(Picture …)`, `(Depth 1 of 3: … mm)`, ściana, wybieranie i przejście wykańczające kieszeni, rzeźbienie V i jego pierścienie, pierwsze płytkie przejście, `(Element 1 of 4 start)` przy **Element po elemencie**, `(End of layer …)` i `(End of the job)`. Komentarz ma najwyżej 70 znaków (program wysyłający, który liczy 128 znaków bufora GRBL, nie wyśle dłuższej linii). **Usuń komentarze** w ustawieniach urządzenia pomija je wszystkie;
* na końcu: w górę na bezpieczną wysokość, `M5`, powrót nad zero, własny G-code urządzenia na koniec i `M30`.

Gdy kolejna warstwa używa innego freza, plik zatrzymuje się na `M0 (Change the bit to: …)` po wyłączeniu wrzeciona. Przy **zmieniaczu narzędzi** zmiana to zamiast tego `T<n> M6` (frez potrzebuje **Numeru w zmieniaczu** w bibliotece). **Chłodziwo** (`M7` / `M8`, `M9`) i linie **odkurzacza** idą za warstwami. Przy **ustawieniach projektu** program liczy od wybranego zera (w `G54`, chyba że urządzenie ma inny kod); przy *Z liczone od spodu materiału* każde Z to wysokość nad spodem. Własny G-code urządzenia, sam początek i sam koniec pliku, jego zmienne i **Format pliku dla sterowania** są na stronie **G-code** ustawień urządzenia ([Urządzenia i kamery](Urzadzenia-i-kamery)). **Postprocesor** z wtyczki (na przykład Mach3 / Mach4 / UCCNC albo LinuxCNC z *G-code dialects*) przepisuje plik na końcu. Zadanie uruchomione przyciskiem **Start** jest wysyłane bez postprocesorów.

Ruchy każdej operacji są w pliku i w podglądzie dokładnie takie, jak zapisane: rampy, helisy, mostki, pierścienie rzeźbienia V na swoich głębokościach.

## Analiza G-code
**Plik → Pokaż plik G-code…** (także na ekranie startowym i przez upuszczenie pliku G-code na okno) otwiera dowolny plik G-code w analizie G-code, w karcie nazwanej jak plik (**Podgląd G-code** · nazwa): jego ścieżkę, płasko albo w 3D, gdy zmienia się Z, **Pokaż przejazdy**, **Kolor według wysokości**, długość cięcia i czas. Przeciąganie przesuwa (w 3D: obraca; przeciąganie prawym przyciskiem albo z Shiftem przesuwa), kółko powiększa, Esc ją zamyka.
