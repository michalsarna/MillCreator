🌐 [English](Menus) · **Polski** · [简体中文](Menus-ZH) · [한국어](Menus-KO)

# Menu

Menu ma ten sam układ w LightCreatorze, MillCreatorze i PenCreatorze (pochodzi z baseCreatora), a MillCreator wstawia w swoje miejsca własne pozycje:

**Plik · Edycja · Wstawianie · Rozmieść · Widok · Maszyna · Frezowanie · Ustawienia · Pomoc** (File · Edit · Insert · Arrange · View · Machine · Milling · Settings · Help)

* **Windows i Linux:** pasek menu jest w oknie, pod paskiem tytułu, gdy otwarty jest rysunek (ekran startowy nie ma paska menu). Działają tam też klawisze pozycji (zob. [Skróty klawiszowe](Skroty-klawiszowe)).
* **macOS:** menu są na pasku menu systemu u góry ekranu, także na ekranie startowym (pozycja, która potrzebuje rysunku, jest tam szara). Pierwsze menu, **MillCreator**, ma **About MillCreator** (ten napis nie jest tłumaczony), usługi, ukrywanie / pokazywanie i **Zakończ** (Quit, Cmd+Q), więc **Plik** nie ma *Zakończ*, a **Pomoc** nie ma *O programie*. Klawisze menu działają tam też, ale pasek systemu pokazuje tylko klawisze pozycji Nowy, Otwórz, Zapisz, Zapisz jako i Zakończ: zob. [Skróty klawiszowe](Skroty-klawiszowe#macos).

Klawisze są zapisane jak w Windows i Linuksie (Ctrl); na macOS Ctrl to Cmd. Pozycja, której teraz nie można użyć, jest szara (na przykład **Zapisz**, **Widok 3D zadania…** i **Eksportuj G-code…**, gdy żaden rysunek nie jest otwarty, **Wyśrodkuj względem siebie**, gdy zaznaczono mniej niż dwa kształty, **Dostosuj obraz…** i **Wektoryzacja obrazu…** bez zaznaczonego obrazu).

## Plik (File)

| Pozycja | Klawisz | Co robi |
|---|---|---|
| **Nowy** (New) | Ctrl+N | Otwiera nowy, pusty rysunek w osobnej karcie, a potem okno **Ustawienia projektu**. Zob. [Szybki start](Szybki-start). |
| **Otwórz…** (Open…) | Ctrl+O | Otwiera projekt (`.cre`) albo rysunek SVG, PDF lub Illustratora w osobnej karcie; projekt, który jest już otwarty, zostaje pokazany, a nie otwarty drugi raz. Wybrany tu DXF, projekt UGS i model 3D (STL, OBJ, 3MF) są importowane do rysunku. Plik upuszczony na okno idzie tą samą drogą, a także obraz albo projekt LightBurn (import) i plik G-code (pokazany w analizie G-code). |
| **Otwórz ostatnie** (Open recent) | | Ostatnie pliki (do 10); **Wyczyść listę** ją opróżnia. |
| **Zapisz** (Save) | Ctrl+S | Zapisuje projekt (`.cre`). |
| **Zapisz jako…** (Save as…) | Ctrl+Shift+S | Zapisuje projekt pod inną nazwą. |
| **Informacje o projekcie…** (Project information…) | | Plik (nazwa, folder, rozmiar, czas utworzenia i zmiany), czas utworzenia projektu, twórca, współtwórcy i edycje. Każdy zapis ręczny zapamiętuje osobę ustawioną w **Ustawienia → Opcje programu → Autor** (imię i nazwisko, e-mail, inne; takie same w każdym programie), czas oraz program z wersją, najwyżej raz na minutę. Twórca jest zapisany z wszystkimi trzema, współtwórca z imieniem i nazwiskiem oraz e-mailem (tylko z imieniem i nazwiskiem, gdy e-mail jest taki jak twórcy). |
| **Ustawienia projektu…** (Project setup…) | | Rozmiar i grubość materiału, zero programu na nim, Z od spodu, obszar roboczy jako materiał. Zob. [Szybki start](Szybki-start#2-ustawienia-projektu). |
| **Importuj ▸ Importuj obraz…** | | Obraz (PNG, JPG, BMP, GIF, WebP) na stronę, z oknem importu. Zob. [Narzędzia projektowe](Narzedzia-projektowe). |
| **Importuj ▸ Importuj SVG…** | Ctrl+I | Ścieżki pliku SVG są dodawane do otwartego rysunku, każda na warstwę o najbliższym kolorze, a jego obrazy na aktywną warstwę. **Otwórz…** zrobiłoby z pliku nową kartę. |
| **Importuj ▸ Importuj Adobe Illustrator / PDF / EPS / VectorCraft…** | | To samo dla pliku PDF, zgodnego z PDF `.ai`, `.ai` starego rodzaju w PostScripcie, pliku EPS albo rysunku VectorCrafta (`.vectorcraft`, razem z obrazami). Plik z warstwami Illustratora pyta, czy układać według koloru, czy według tych warstw. |
| **Importuj ▸ Importuj DXF…** | | DXF w ASCII jako obrysy; jego warstwy trafiają na wolne warstwy projektu. |
| **Importuj ▸ Importuj projekt LightBurn / MillMage…** | | Kształty projektu LightBurna (`.lbrn2` / `.lbrn`) albo MillMage'a (`.mage`). |
| **Importuj ▸ Importuj projekt UGS…** | | Projekt `.ugsd` z UGS Designera, ze sposobami cięcia jako warstwami. |
| **Importuj ▸ Importuj model 3D jako relief…** | | Model STL, OBJ lub 3MF jako mapa głębokości na warstwie reliefu. Zob. [Warstwy i operacje](Warstwy-i-operacje#obrazy). |
| **Importuj ▸ Importuj wtyczką…** | | Plik, który czyta wtyczka. Zob. [Wtyczki](Wtyczki). |
| **Importuj ▸ Generuj kształt…** | | Okno generatorów kształtów z wtyczek (także w menu **Wstawianie**). |
| **Eksportuj ▸ Eksportuj G-code…** | | To samo co **Frezowanie → Eksportuj G-code…**. |
| **Eksportuj ▸ Eksportuj SVG…** | | Cały rysunek jako SVG, w rozmiarze obszaru roboczego. Krzywe i obrazy zostają. |
| **Eksportuj ▸ Eksportuj PLT / DXF…** | | Obrysy całego rysunku jako HPGL (`.plt`, jeden pisak na warstwę) albo DXF R12, zależnie od wybranego rozszerzenia. To kształty, a nie ruchy maszyny. |
| **Eksportuj ▸ Eksportuj DXF…** | | Cały rysunek jako DXF obecnego rodzaju (AutoCAD 2007); krzywe są spłaszczane do 0,01 mm. |
| **Eksportuj ▸ Eksportuj DXF R12 (starszy)…** | | To samo jako DXF R12, dla starszych programów i ploterów tnących (nazywany też *legacy*). |
| **Eksportuj ▸ Eksportuj Adobe Illustrator…** | | Obrysy jako plik Illustratora w postaci PostScript, z krzywymi, osobna warstwa Illustratora dla każdej warstwy projektu. Obrazy są pomijane. |
| **Eksportuj ▸ Eksportuj projekt LightBurn…** | | Projekt LightBurna (`.lbrn2`, albo `.lbrn`, gdy tak nazwiesz plik): kształty z krzywymi i obrazy, osobna warstwa LightBurna dla każdej warstwy projektu. |
| **Eksportuj ▸ Eksportuj projekt MillMage…** | | To samo jako projekt MillMage (`.mage`), materiał w rozmiarze obszaru roboczego. |
| **Eksportuj ▸ Eksportuj relief jako STL…** | | To samo co **Frezowanie → Eksportuj relief jako STL…**. |
| **Eksportuj ▸ Rysunek techniczny ▸** | | Rysunek techniczny jako **PDF**, **PNG**, **JPG**, **DXF** albo **DXF R12 (starszy)**. DXF to arkusz A4 taki, jak drukowany, w milimetrach: obrysy, linie cienkie i przerywane oraz napisy na osobnych warstwach; wymiary podają prawdziwe rozmiary. |
| **Eksportuj ▸ Eksportuj zaznaczenie jako SVG…** | | Zapisuje zaznaczone kształty (wszystkie, gdy nic nie jest zaznaczone) jako SVG. |
| **Eksportuj ▸ Eksportuj zaznaczenie jako DXF…** | | To samo jako DXF obecnego rodzaju, z warstwą DXF dla każdej warstwy projektu. |
| **Pokaż plik G-code…** (View G-code file…) | | Otwiera plik G-code w analizie G-code: jego ścieżkę w 2D lub 3D, długość cięcia i czas. |
| **Drukuj…** (Print…) | Ctrl+P | Drukuje projekt na drukarce papierowej albo zapisuje go jako PDF. |
| **Zakończ** (Quit) | Ctrl+Q | Kończy program; najpierw pyta o niezapisaną pracę. Nie na macOS (tam jest w menu **MillCreator**). |

## Edycja (Edit)

| Pozycja | Klawisz | Co robi |
|---|---|---|
| **Cofnij** (Undo) | Ctrl+Z | Cofa ostatnią zmianę. |
| **Ponów** (Redo) | Ctrl+Y | Wykonuje ją ponownie (także Ctrl+Shift+Z). |
| **Kopiuj** (Copy) | Ctrl+C | Kopiuje zaznaczone kształty. |
| **Wklej** (Paste) | Ctrl+V | Wstawia skopiowane kształty. |
| **Powiel** (Duplicate) | Ctrl+D | Kopiuje zaznaczenie jednym krokiem. |
| **Usuń** (Delete) | Del | Usuwa zaznaczenie (Delete albo Backspace); gdy narzędziem węzłów zaznaczono węzły, usuwa węzły. |
| **Zaznacz wszystko** (Select all) | Ctrl+A | Zaznacza wszystkie kształty. |

## Wstawianie (Insert)

Narzędzia lewej palety, które wstawiają obiekty; pozycja wybiera narzędzie (używane jest zaznaczone ptaszkiem; nie na pasku menu macOS, który zaznacza tylko **Siatka**, **Przyciągaj do siatki**, **Przyciągaj do obiektów**, język i schemat kolorów), a litera w nazwie to jego klawisz:

**Prostokąt (R)**, **Elipsa (E)**, **Trójkąt (Y)**, **Gwiazda (S)**, **Wielokąt (G)**, **Serce (K)**, **Spirala (I)**, **Linia (L)**, **Linia łamana / pióro (P)**, **Tekst (T)**.

Dalej **Generuj kształt…** (generatory z wtyczek, zob. [Wtyczki](Wtyczki)) i **Online clipart…** (ta pozycja nie jest tłumaczona; otwiera kartę **Clipart** i okno **Cliparty z internetu**, wyszukiwanie darmowych obrazków w internecie). Zob. [Narzędzia projektowe](Narzedzia-projektowe).

## Rozmieść (Arrange)

| Pozycja | Klawisz | Co robi |
|---|---|---|
| **Wyrównaj do lewej**, **Wyśrodkuj w poziomie**, **Wyrównaj do prawej**, **Wyrównaj do góry**, **Wyśrodkuj w pionie**, **Wyrównaj do dołu** | | Wyrównują zaznaczone kształty. |
| **Wyśrodkuj na stole** (Centre on bed) | | Stawia zaznaczenie na środku obszaru roboczego. |
| **Wyśrodkuj względem siebie** (Centre on each other) | | Stawia zaznaczone kształty na jednym środku (dwa lub więcej). |
| **Odbij w poziomie**, **Odbij w pionie** | | Odbijają zaznaczenie. |
| **Obróć 90° w prawo**, **Obróć 90° w lewo** | | Obracają zaznaczenie o ćwierć obrotu. |
| **Grupuj** (Group) | Ctrl+G | Robi z zaznaczonych kształtów jedną grupę. |
| **Rozgrupuj** (Ungroup) | Ctrl+Shift+G / Ctrl+U | Rozbija grupę. |
| **Zablokuj** (Lock) | Ctrl+L | Kształtów nie można już przesuwać ani zmieniać. |
| **Odblokuj** (Unlock) | Ctrl+Shift+L | Zwalnia zablokowane kształty. |
| **Przesuń na wierzch**, **Przesuń na spód** | | Kolejność kształtów. |
| **Edytuj węzły** (Edit nodes) | N | Narzędzie węzłów: przesuwanie punktów linii. |
| **Zamień na ścieżkę** (Convert to path) | | Zamienia prostokąt, elipsę, gwiazdę… na ścieżkę, której węzły można edytować. |
| **Suma**, **Część wspólna**, **Odejmij**, **Różnica symetryczna** | | Operacje logiczne na dwóch lub więcej kształtach. |
| **Przesuń obrys…**, **Zaokrąglij rogi…**, **Zamień na krzywe** | | Większy lub mniejszy obrys, zaokrąglone rogi, krzywe z linii. |
| **Połącz ścieżki automatycznie…**, **Zamknij ścieżkę z tolerancją…** | | Łączą stykające się linie w ścieżki, zamykają prawie zamknięte ścieżki. |
| **Narożniki dogbone / T-bone…** | | Wycięcia w wewnętrznych narożnikach, żeby kwadratowa część weszła w rowek wycięty okrągłym frezem. |
| **Tablica siatkowa…**, **Tablica kołowa…**, **Kopiuj wzdłuż ścieżki…**, **Tekst na ścieżce…** | | Kopie w wierszach i kolumnach, wokół środka albo wzdłuż ścieżki; tekst wygięty wzdłuż ścieżki. |
| **Przytnij kształtem…**, **Usuń duplikaty**, **Rozdziel**, **Uprość…** | | Przycinanie linii kształtem, usuwanie podwójnych kształtów, jeden kształt na obrys, mniej punktów. |
| **Tekst seryjny…**, **Kod kreskowy / QR…**, **Rozmieść kształty (nesting)…**, **Pomiar…** | | Numerowane kopie tekstu, kody jako obrysy, upakowanie kształtów na obszarze, wymiary i odległości. |
| **Dostosuj obraz…**, **Wektoryzacja obrazu…** | | Zmiana obrazu na stronie; zamiana go na obrysy. |
| **Edytuj obraz…** | | Edytor zdjęć zaznaczonego obrazu: pędzel, gumka, klonowanie, wypełnienie, w szarościach. |
| **Zamień na obraz…** | | Zaznaczone kształty (bez obrazów) jako jeden obraz, z jego rozdzielczością i rozmiarem. |
| **Obrysuj w stylu…** | | Rysuje zaznaczony obraz na nowo liniami w jednym z 21 stylów. Zobacz [Obrysuj w stylu](Obrys-w-stylu). |
| **Wielokąty geometryczne…** | | Zaznaczony obraz jako geometryczne wielokąty (low poly) z odstępem między nimi i wokół obrysu: okno obrysu w stylu na tym stylu. Zobacz [Obrysuj w stylu](Obrys-w-stylu). |
| **Dodaj jako strefę zakazaną** (Add as no-go zone) | | Każdy zaznaczony, niezablokowany kształt staje się strefą zakazaną urządzenia (okręgiem, gdy jest okrągły, w przeciwnym razie prostokątem wokół niego) i znika z rysunku. Jest też w menu prawego przycisku. |

Wszystkie są opisane w [Narzędziach projektowych](Narzedzia-projektowe).

## Widok (View)

| Pozycja | Klawisz | Co robi |
|---|---|---|
| **Siatka**, **Przyciągaj do siatki**, **Przyciągaj do obiektów** | | Przełączniki (zaznaczone, gdy włączone). Samą siatkę ustawia się w **Ustawienia → Opcje widoku…**. |
| **Powiększ** (Zoom in) | Ctrl++ | Powiększa wokół środka obszaru roboczego (klawisz to Ctrl i `=`). |
| **Pomniejsz** (Zoom out) | Ctrl+- | Pomniejsza. |
| **Dopasuj stół do okna** (Fit bed to window) | Ctrl+Shift+0 | Cały obszar roboczy w oknie. |
| **Dopasuj do wszystkich obiektów** (Fit all objects) | Ctrl+Shift+9 | Wszystkie kształty w oknie. |
| **Automatycznie dopasuj obszar roboczy do okna** | | Przełącznik (zaznaczony, gdy włączony, poza macOS): obszar roboczy dopasowuje się do okna przy zmianie jego rozmiaru (ręczne powiększanie go wyłącza). |
| **Podziel widok: obok siebie**, **Podziel widok: jeden nad drugim** | | Dzielą środkową część okna na panele (gdy jest jeden, dochodzi drugi). |
| **Jeden widok** (Single view) | | Wszystkie karty znów w jednym panelu. |
| **Pokaż nakładkę z kamery** | | Pokazuje lub ukrywa obraz pod rysunkiem. |
| **Pokaż strefy zakazane** (Show no-go zones) | | Rysuje na czerwono strefy zakazane urządzenia; wyszarzona, gdy urządzenie ich nie ma. |
| **Rysunek techniczny** (Technical drawing) | | Pokazuje albo chowa rysunek techniczny (wcześniej przycisk nad edytorem). |
| **Podgląd** (Preview) | | Pokazuje albo chowa podgląd, jak przycisk **Podgląd…**. |
| **Podgląd G-code** (Preview G-code) | | G-code zadania w karcie, jak przycisk **Podgląd G-code**. |
| **Nakładka z…** | | Zdjęcie albo obraz na żywo z kamery pod rysunkiem, ustawiane czterema narożnikami albo punktami odniesienia. Zapisywana w projekcie. |

Panele i karty: [Narzędzia projektowe](Narzedzia-projektowe).

## Maszyna (Machine)

Najpierw ustawienia maszyny, potem to, co na niej działa. Zob. [Sterowanie maszyną](Sterowanie-maszyna).

| Pozycja | Co robi |
|---|---|
| **Zmień urządzenie…** (Switch device…) | Wraca do ekranu startowego, aby wybrać inne urządzenie. |
| **Ustawienia urządzenia…** (Device settings…) | Ustawienia używanego urządzenia (strony są opisane w [Urządzeniach i kamerach](Urzadzenia-i-kamery)). |
| **Ustawienia firmware ($$)…** | Ustawienia sterownika GRBL, z kopiami zapasowymi. |
| **Kalibracja…** (Calibration…) | Kroki na milimetr i prostopadłość osi. |
| **Czujnik długości narzędzia…** (Tool length sensor…) | Kreator czujnika długości narzędzia. |
| **Strefy zakazane…** (No-go zones…) | | Okno urządzenia na stronie **Strefy zakazane**. |
| **Wskaż zero programu** (Pick the zero of the program) | | Następne kliknięcie w obszar roboczy ustawia zero programu (jak **Wskaż na obszarze roboczym** na karcie Urządzenie). |
| **Znajdź środek** (Find the centre) | | Sonda zawieszona w otworze dotyka jego czterech ścian i robi ze środka zero X i Y (jak na karcie Sterowanie; wymaga połączonej maszyny). |
| **Zapisane pozycje…** (Saved positions…) | | Pokazuje kartę Sterowanie z zapisanymi pozycjami. |
| **Strona do frezowania ▸** (Side to cut) | | Wierzch albo spód (po odwróceniu) zadania dwustronnego (jak na karcie Sterowanie). |
| **Urządzenia sterujące ▸** | Ustawienia urządzeń sterujących… otwiera okno klawiatur i padów oraz ich klawiszy; Urządzenie sterujące tej maszyny… wybiera urządzenie otwartej maszyny. Zobacz [Urządzenia sterujące](Urzadzenia-sterujace). |
| **Diagnostyka i statystyki…** | Wejścia sterownika, zadania, godziny, alarmy i błędy, przypomnienia o konserwacji, eksport raportu. |
| **Udostępnij w sieci (ser2net)…** (Share over network (ser2net)…) | Tylko Linux: udostępnia port szeregowy maszyny w sieci. |
| **Obrys** (Frame) | Obchodzi prostokąt zadania (wymaga podłączonej maszyny). |
| **Rozpocznij zadanie** (Start job) | Wysyła zadanie (wymaga podłączonej maszyny). |
| **Start od wiersza…** (Start from line…) | Zaczyna zadanie od wiersza programu. |
| **Sprawdź program** (Check the program) | Sterownik przechodzi program w trybie sprawdzania (`$C`): nic się nie rusza, a wiersze, których nie rozumie, są zgłaszane. Wymaga połączonej maszyny. |

## Frezowanie (Milling)

| Pozycja | Klawisz | Co robi |
|---|---|---|
| **Biblioteka frezów…** (Bit library…) | | Gotowe frezy i twoje. Zob. [Biblioteka frezów](Biblioteka-frezow). |
| **Biblioteka noży…** (Knife library…) | | Gotowe noże wleczone i twoje. Zob. [Narzędzia projektowe](Narzedzia-projektowe#nóż-wleczony). |
| **Presety warstw…** (Layer presets…) | | Okno presetów warstw: zapisz aktywną warstwę pod nazwą albo nałóż na nią preset. |
| **Operacja aktywnej warstwy ▸** (Operation of the active layer) | | Wszystkie operacje: wybrana staje się operacją aktywnej warstwy (jak na karcie Warstwy). |
| **Umieść mostki ręcznie** (Place tabs by hand) | | Włącza (i wyłącza) stawianie mostków na konturach myszą (jak na karcie Warstwy). |
| **Dodaj otwory bazujące** (Add alignment holes) | | Dwa otwory na kołki zadania dwustronnego, na pustej warstwie (jak na karcie Materiał). |
| **Widok 3D zadania…** (3D view of the job…) | Ctrl+Shift+P | Otwiera kartę **Podgląd**: materiał, cięcia i ruchy w 3D, z animacją. Zob. [Widok 3D i G-code](Widok-3D-i-G-code). |
| **Podgląd G-code** (Preview G-code) | | G-code zadania jako tekst na karcie, bez zapisywania (to samo co przycisk **Podgląd G-code**). |
| **Pokaż rysunek techniczny…** (Show technical drawing…) | | Element jako rysunek techniczny: widok z przodu, z boku i z góry, z wymiarami i tabliczką. Także **Widok → Rysunek techniczny**. |
| **Eksportuj G-code…** (Export G-code…) | Ctrl+E | Pyta o nazwę pliku (`nazwa.nc`) i zapisuje G-code projektu, przez włączone postprocesory. To samo co przycisk **Zapisz G-code**. |
| **Eksportuj relief jako STL…** | | Zapisuje relief 3D obrazu jako model STL (tylko gdy na warstwie z metodą relief 3D jest obraz). |

## Ustawienia (Settings)

| Pozycja | Co robi |
|---|---|
| **Opcje widoku…** (View options…) | Siatka główna i pomocnicza, kolory obszaru roboczego, grubość linii, **Pokaż nazwy warstw**, **Podgląd G-code po zapisaniu**, **Pokaż nazwy zmiennych**. Zob. [Ustawienia i pliki](Ustawienia-i-pliki). Rozmiar czcionki i kolory **konsoli G-code**. |
| **Opcje programu…** (Program options…) | **Szukaj nowszej wersji przy uruchamianiu programu**; **Jakość renderowania** (1 szybko … 5 ostro) widoku 3D.; **Automatyczny zapis**: zapisuj pracę automatycznie (plik z nazwą na miejscu, bez nazwy do pliku odzyskiwania) i jak często (od 10 s do godziny, na początek 2 min). **Rysuj widok 3D kartą graficzną** (na początku włączone; zobacz [Widok 3D i G-code](Widok-3D-i-G-code#jak-rysowany-jest-widok-3d)). **Serwer MCP**: pozwól asystentom AI rysować programem (zobacz [Serwer WWW i API](Serwer-WWW-i-API)). **Ustawienia projektu**: pokazuj okno ustawień projektu dla nowego projektu (domyślnie włączone; wyłączone — nowy projekt zaczyna się na obszarze roboczym maszyny, tak jak po **Pomiń**). **Projekty innych programów**: informuj, gdy projekt został utworzony w innym z programów, zanim się otworzy (zob. [Instalacja](Instalacja)). |
| **Wtyczki…** (Plugins…) | Instalowanie, włączanie, wyłączanie i usuwanie wtyczek, oficjalna lista. Zob. [Wtyczki](Wtyczki). |
| **Język ▸** (Language) | 38 języków programu. |
| **Schemat kolorów ▸** (Colour scheme) | 18 schematów kolorów okna oraz świąteczne w okolicy Bożego Narodzenia, Nowego Roku, Halloween, Wielkanocy i Chińskiego Nowego Roku. |

## Pomoc (Help)

| Pozycja | Co robi |
|---|---|
| **Strona projektu na GitHubie** | Otwiera repozytorium MillCreatora w przeglądarce. |
| **Pobierz kopię zapasową…** (Download backup…) | Zapisuje ustawienia i wspólną galerię clipartów w jednym pliku zip. Zob. [Ustawienia i pliki](Ustawienia-i-pliki). |
| **Przywróć z kopii zapasowej…** (Restore from backup…) | Wczytuje taki plik zip z powrotem. |
| **Krótki przewodnik** (Quick guide) (F1) | Przewodnik w programie, z wyszukiwarką. |
| **Eksportuj diagnostykę (zip)…** (Export diagnostics (zip)…) | Jeden plik z raportem, ustawieniami i konsolą, do dołączenia do zgłoszenia błędu. |
| **Sprawdź aktualizacje…** (Check for updates…) | Szuka nowszego wydania MillCreatora. |
| **O programie** (About) | Wersja, licencja i podziękowania. Nie na macOS (tam **MillCreator → About MillCreator**). |
