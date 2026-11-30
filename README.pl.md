[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · **Polski** · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **TURBOCURSA**

Wersja: 1.20.1 · Ostatnia aktualizacja: 22 listopada 2026

## Czym jest

TURBOCURSA to pseudo-trójwymiarowa gra wyścigowa w stylu arcade, napisana w Rust metodą clean-room: oryginalny silnik, grafika, muzyka i nazwa, bez kodu, zasobów ani znaków towarowych z jakiejkolwiek istniejącej gry. Wszystko, co widać i słychać, jest generowane z ziarna (seed): fraktalne drzewa, skały, chmury, mgławice, zorze polarne i mandelbrotowskie banery punktów kontrolnych, a także proceduralna ścieżka dźwiękowa i dźwięk silnika. Biblioteka rdzenia nie ma zależności uruchomieniowych.

Dziewiętnaście generowanych krajobrazów: las, pustynia, zmierzch, kolosalne drzewa-światy, których korony ukrywają się w chmurach, czerwone warstwowane mesy, pływające wyspy z wodospadami i planetą z pierścieniami, lustrzane jezioro pod dwoma księżycami, tundra z zorzą polarną i padającym śniegiem, wulkan z żyłami lawy, fraktalna smuga dymu i rekurencyjne błyskawice, rozświetlona słońcem otchłań z koralami i wodorostami, kosmos z mgławicą zbioru Julii i tęczową drogą, neonowa cytadela z piramid Sierpińskiego i brył Mengera oraz świecąca dżungla grzybni. Każdy etap łączy w łańcuch jeden klasyczny i trzy nowsze krajobrazy w kolejności zależnej od ziarna. Jeszcze sześć światów, możliwych i niemożliwych: odwrócony świat z drugim pasmem gór wiszącym z nieba, pryzmatyczna pustynia pod widmowymi pasmami zórz, zegarowy świat gigantycznych obracających się kół zębatych, morze chmur, czarna dziura z soczewkowanym pierścieniem akrecyjnym oraz fraktalny kanion z pasiastych warstw.

## Użycie

- Natywnie: `cargo run --release --features native --bin turbo` (dodaj `--versus` dla 2 graczy, `--daily` dla etapu dnia, `--seed N` dla stałego etapu, `--lang xx` dla języka).
- Web: `./build_web.sh` tworzy jeden plik offline `dist/turbocursa.html` (sterowanie dotykowe, wybór języka, rekord osobisty). Parametry: `?versus`, `?daily`, `?seed=N`, `?lang=xx`.
- Sterowanie: strzałki lub WASD, spacja = turbo, Enter = ponów, M = wycisz. Gracz 2: WASD + lewy Shift.
- Interfejs i dokumentacja: angielski, rumuński, francuski, włoski, hiszpański, portugalski, niemiecki, węgierski. Tekst w grze używa czcionki pikselowej; znaki diakrytyczne są rysowane jako znaczek nad literą.
- Tryby: `--mode campaign|timetrial|endless|rush|collector|slalom|mirror|blackout|zen`, `--cpu` (wyścig z rywalem komputerowym), `--versus` (2 graczy); web: `?mode=NAME`. Kariera: `--career` (dywizje, ligi i puchary, z zapisem)
- Demo: `--demo` pozwala pilotowi AI jeździć we wszystkich trybach na wszystkich poziomach trudności, etap po etapie (samochód demo ma tarczę i nie zużywa paliwa; nic nie jest zapisywane)
- Pauza: `Esc` wstrzymuje trwający etap (Esc wznawia, Enter uruchamia od nowa); gra również pauzuje się, gdy okno traci fokus. `--calm` (lub systemowe ustawienie ograniczenia ruchu w przeglądarce) usuwa drżenie ekranu i łagodzi błyski; `--help` i `--version` wypisują opcje.

## Tryby gry

- **Kampania** — Pokonaj zegar na czterech generowanych krajobrazach; punkty kontrolne dodają czas.
- **Jazda na czas** — Bez ruchu drogowego, zegar liczy w górę: dojedź do mety jak najszybciej.
- **Nieskończony** — Okrążenia bez końca: każde okrążenie to zupełnie nowy generowany etap, +25 s za każde.
- **Godzina szczytu** — Potrójny ruch; każde wyprzedzenie daje 0,8 sekundy.
- **Polowanie na kule** — Podążaj za płynącymi fraktalnymi szlakami kul; każda dodaje czas i kombo.
- **Slalom przez obręcze** — Przejeżdżaj przez obręcze: każde przejście podnosi mnożnik kombo, chybienie kosztuje sekundę.
- **Odwrócenie** — Kierowanie odwraca się na lustrzane odbicie przez sześć sekund z każdych czternastu.
- **Zaciemnienie** — Ciemność: widoczny jest tylko stożek reflektorów, krajobraz to pogłoska.
- **Zen** — Bez zegara, bez ruchu, bez wypadków: po prostu jedź przez niekończące się krajobrazy.
- **Z komputerem** — Wyścig z rywalem sterowanym przez komputer na tym samym etapie, podzielony ekran.
- **2 graczy** — Dwoje ludzi, jeden etap, podzielony ekran: wygrywa pierwszy na mecie.

## Kariera

Uruchom z `--career` (web: `?mode=career`). Postęp zapisuje się automatycznie (natywnie plik `~/.turbocursa_career`, w przeglądarce `localStorage`).
- **Dywizje** — Brąz, Srebro, Złoto, Platyna, Diament. Każdy sezon to liga z sześcioma kolejkami i 12 kierowcami: trzech najlepszych awansuje, trzech ostatnich spada; mistrz Diamentu zdobywa dziką kartę do Pucharu Świata.
- **Puchary z rundami eliminacyjnymi** — Twój czas okrążenia jest porównywany z symulowanymi rywalami, których siła rośnie wraz z pucharem i dywizją; najwolniejsi odpadają w każdej rundzie (16 → 8 → 4 → finał w pucharze krajowym; do 32 → 24 → 16 → 8 → 4 → finał w Pucharze Świata).
- **Wielokrotne kwalifikacje** — Dwie szanse *repesażu* (repechage) w każdym pucharze: jeśli odpadniesz, najlepsi z wyeliminowanych ścigają się ponownie, a dwóch pierwszych wraca.
- **Drabinka** — Dotrzyj do finału swojego **pucharu krajowego**, aby zakwalifikować się do **pucharu kontynentalnego**; dotrzyj do jego finału, aby wejść do **pucharu interkontynentalnego**; dotrzyj do tego finału, aby awansować do **Pucharu Świata**.
- **Każdy kraj** — 196 krajów na sześciu kontynentach; możesz też wziąć udział w pucharze krajowym dowolnego innego kraju (puchary gościnne) i zdobyć za każdy trofeum do gabloty z trofeami.
- **Rankingi** — ranking światowy 300 kierowców plus ty, ranking narodów, tabela ligowa i twoje statystyki.

## Samochody krajów

Każdy kraj ma własny samochód wyścigowy: malowanie w barwach narodowych (przybliżone, oryginalna grafika) z tablicą rejestracyjną oraz profil prowadzenia (prędkość maksymalna, przyspieszenie, przyczepność, 2–4 ładunki turbo). Profil jest budżetem o sumie zerowej, więc żaden kraj nie ma samochodu jednoznacznie lepszego. Wybierz go za pomocą `--car RO` (lub `--car random`), `?car=RO` w sieci, albo przeglądaj wszystkie w garażu trybu kariery; w karierze samochód twojego kraju jest używany automatycznie.

## Poziom trudności, pojazdy, przeszkody i bonusy

- **5 poziomów trudności** — Łatwy, Normalny, Trudny, Ekspert, Szalony: skalują czas początkowy i bonusy punktów kontrolnych (×2,0 … ×1,6), ilość i prędkość ruchu, liczbę przeszkód i bonusów na drodze oraz to, ile prędkości kosztuje kolizja. W trybie kariery poziom czyni też symulowanych rywali silniejszymi lub słabszymi.
- **19 klas pojazdów** dla twojego samochodu: samochód sportowy, sedan, miejski mikrosamochód, ciężarówka, ciągnik siodłowy z naczepą (TIR), motorower, motocykl, trójkołowiec, tuk-tuk, quad, buggy, bolid formuły, samochód rajdowy, pickup, van, autobus, ciągnik rolniczy, limuzyna i monster truck. Każda zachowuje malowanie i profil prowadzenia kraju oraz dodaje własny kompromis: prędkość maksymalną, przyspieszenie, przyczepność, szerokość, odporność na zniszczenia i zegar. Pojazdy dwukołowe są wąskie, zwinne i kruche; autobusy, ciągniki i monster trucki są szerokie i wytrzymałe; bolid formuły jest najszybszy i najbardziej kruchy.
- **Ruch mieszany**: samochody, mikrosamochody, ciężarówki, ciągniki siodłowe z naczepą, autobusy, ciągniki rolnicze, motocykle i trójkołowce; im wyższy poziom, tym więcej pojazdów ciężkich.
- **Na drodze**: przeszkody (pachołki, plamy oleju, bariery, dziury, kałuże, błoto) i bonusy (+4 s, dodatkowy ładunek turbo, zwiększenie prędkości, tarcza, monety, zamrożenie ruchu, ×2 wynik). Aktywne efekty pokazują się jako kolorowe paski pod zegarem.
- **Ekran wyboru** na początku każdej gry: ← → pojazd, ↑ ↓ poziom trudności, Enter aby zacząć, Backspace aby do niego wrócić. `--class` / `--level` / `--nopick` (natywnie) lub `?class=…&level=…` / dwa selektory (web) go pomijają; w trybie kariery użyj wierszy *Poziom trudności* / *Pojazd* w hubie.

## Świat, systemy i narzędzia

- **Pogoda i nawierzchnie** — 11 rodzajów pogody (bezchmurnie, deszcz, burza, mgła, śnieg, zamieć, burza piaskowa, grad, gołoledź, upał, opad popiołu) i 6 nawierzchni (asfalt, zamarznięte jezioro, solnisko, pole lawy, wydmy, bagno) zmieniają przyczepność, widoczność i wygląd; zostaw je na Auto lub wybierz je (`--weather`, `--surface`, `?weather=`, `?surface=`).
- **Dzień i noc** — świt, dzień, zmierzch lub noc (`--time`, `?time=`), z reflektorami, gwiazdami i świerszczami.
- **Życie przy drodze** — mosty, tunele, wiadukty i przełęcze górskie; przejazdy kolejowe z pociągami; błąkające się zwierzęta; rampy i płyty przyspieszające; policja ścigająca piratów drogowych (złapanie oznacza dyskwalifikację).
- **Paliwo i uszkodzenia** — paliwo się zużywa, a stacje je uzupełniają; kolizje uszkadzają nadwozie i silnik (mniejsza prędkość maksymalna, wolniejsze przyspieszenie, luźniejsze kierowanie), a stacje je naprawiają.
- **Skrzynia biegów, opony i ustawienia** — skrzynia automatyczna lub ręczna (E / Q zmieniają bieg, T przełącza); opony szosowe, deszczowe, śniegowe i terenowe oraz cztery ustawienia (zrównoważone, sprint, docisk, ekonomiczne): `--tyre`, `--setup`.
- **Ranga 0–999 i odpowiedzialna gra** — ranga rośnie wraz z doświadczeniem i skaluje trudność (`--rank N`, aby ją nadpisać); liczona jest seria dni, przypomnienie sugeruje przerwę po długiej sesji, a komunikat mówi, kiedy na dziś wystarczy.
- **Odznaki i kolekcje** — 25 odznak i kolekcja przejechanych klas, rodzajów pogody, nawierzchni, pór dnia i krajów.
- **Wyzwanie dnia** — `--daily` / `?daily`: ten sam etap, pojazd i warunki dla wszystkich, z krótkim kodem wyniku do porównania.
- **Duch** — twój najlepszy przejazd etapu jest odtwarzany jako błękitny duch z różnicą czasu (zapisywany w `~/.turbocursa_ghost_*` lub `localStorage`; najlepszy na stałym ziarnie lub na etapie dnia).
- **Rajd** — `--rally` / `?mode=rally`: pięć etapów od świtu do nocy ze zmienną pogodą i nawierzchnią; uszkodzenia, paliwo i zużycie opon przechodzą dalej; minuty w parku serwisowym liczą się na twoją niekorzyść; ostateczna pozycja jest wyliczana względem 15 symulowanych załóg.
- **Tryb foto** — P wolna kamera (strzałki ją przesuwają), H pokazuje lub ukrywa HUD, C zapisuje PNG (`turbocursa_photo_N.png`; w przeglądarce jest pobierany).
- **Sterowanie** — klawiatura, przyciski dotykowe, pad w przeglądarce (drążki lub d-pad kierują, RT/A gaz, LT/B hamulec, X turbo, Start potwierdź, Select wstecz, LB/RB biegi, Y ręczna) oraz kierowanie przechyłem na telefonach (przycisk ⟲).
- **Dostępność** — filtry dla daltonistów (`--colorblind protan|deutan|tritan|contrast`), asysty utrzymujące tor w zakrętach, centrujące samochód i łagodzące ściany (`--assist 1..3`), tryb wolny (`--slow 70` = 70% prędkości maksymalnej) oraz duży interfejs (`--large`).
- **Dźwięk** — proceduralny silnik z biegami, wiatr, deszcz, burza, grad, syreny, sygnały pociągów, lód, pikanie ostrzeżenia o paliwie, uszkodzony silnik i odgłosy zwierząt.
- **Projektant etapów i kody** — `--design` (web: `?mode=design`): wybierz ziarno, tryb, pojazd, poziom, pogodę, nawierzchnię, porę dnia, cztery krajobrazy, jak kręta i pagórkowata jest droga oraz jak długa; wykres pokazuje podgląd drogi. Każdy etap ma krótki kod `TCS1-…` z kontrolą literówek: przejedź go przez `--code CODE` lub `?code=CODE`; dwanaście wyselekcjonowanych etapów o stałym układzie: `--showcase` je wypisuje, `--showcase N` przejeżdża jeden; w wersji webowej naciśnij L, aby go pokazać i skopiować link.
- **Miasta i przepisy ruchu** — każdy etap przecina miasta z bulwarami i ulicami: fasady, chodniki, przejścia dla pieszych, sygnalizacja świetlna (zielone, żółte, czerwone), piesi i ograniczenie prędkości. Przejechanie na czerwonym, przekroczenie prędkości lub niezatrzymanie się przed pieszym wzywa policję (na Łatwym zamiast tego mandat kosztuje czas); potrącenie pieszego kosztuje czas i uszkodzenia.
- **Odpowiedzialna jazda się opłaca** — zatrzymanie na czerwonym, ustąpienie pierwszeństwa, przestrzeganie limitu i przejazd przez miasto bez wykroczenia dają wynik, czas i mnożnik do x3 („GOOD DRIVER”, „CLEAN CITY”); każde wykroczenie zeruje serię. Przepuszczenie karetki lub wozu strażackiego z włączoną syreną również się opłaca, zablokowanie ich jest wykroczeniem.
- **Korki, objazdy i RadarMap** — niektóre etapy mają korek: stojącą kolejkę z krętą szczeliną, przez którą można się przeczołgać (wjechanie w nią to kolizja). Zjazd w prawo przed korkiem prowadzi na wolną ulicę; RadarMap zorientowana kursem w HUD pokazuje drogę przed tobą, miasta, korek na czerwono, objazd na zielono, sygnalizację świetlną oraz czas przejazdu przez korek główną drogą w porównaniu z zjazdem.
- **Pojazdy uprzywilejowane i helikoptery** — karetki i wozy strażackie wyprzedzają z migającymi światłami; miejsce wypadku (helikopter lądujący na drodze, gdy się zbliżasz, karetka i wóz strażacki) blokuje prawy pas i zostawia lewy wolny; helikopter drogowy wisi nad miastami i korkami.
- **Pojazdy specjalne na drodze i w powietrzu** — ruch dzieli 29 rodzajów: karetka, wóz strażacki, pług śnieżny, pomoc drogowa, roboty drogowe, zamiatarka, samochód do przewozu gotówki, autobus szkolny, taksówka, ciężarówka wojskowa, wóz z lodami, ciągnik, śmieciarka, autobus miejski, cysterna z paliwem, betoniarka, furgon pocztowy, limuzyna, kamper i motocykl kurierski, plus dziewięć statków powietrznych (samolot pasażerski, dwupłatowiec z banerem, balon na ogrzane powietrze, sterowiec, dron dostawczy, myśliwce, paralotnia, śmigłowiec ratunkowy, UFO), które rzucają cień na drogę i nigdy z tobą nie kolidują. Każdy ma własny wygląd i dźwięk.
- **Misje, tor próbny, parkowanie** — odbierz paczkę lub pasażera i dostarcz do zatoki, zanim skończy się czas; trasa ma tor próbny (nachylenie, obręcze slalomu, rampa) oraz parkingi zapowiadane przez bramownice, z których każdy daje bonus.
- **Odblokowywane pojazdy służbowe** — radiowóz (10 czystych miast), karetka (8 dostaw), wóz strażacki (3 wyzwania dnia i 4 bonusy z toru próbnego lub parkowania), helikopter (pozostałe trzy plus 7 wyzwań dnia). Mogą łamać przepisy ruchu, ruch ustępuje im drogi, a helikopter leci nad ruchem i ląduje przy niskiej prędkości.
- **Wydarzenia i dodatki** — mistrzostwa po 7, 10 lub 15 etapów oraz ośmioetapowa trasa po kraju (`--champ`, `--tour`, kod `TCC1-…`); wyzwanie tygodnia ze zmiennym modyfikatorem (`--weekly`); import i eksport ducha (`--ghost`, `--ghost-export`); widoczna stawka 8–16 rywali z polami startowymi, odwróconymi polami i okrążeniem kwalifikacyjnym (`--pack`, `--inverted`, `--qualify`); podzielony ekran dla 3–4 graczy z uzupełnieniem przez CPU (`--players`); rozwidlenia trasy (szybka po lewej, widokowa po prawej) z helikopterem wskazującym drogę; pościg z radiowozem; łańcuch wyprzedzeń wart od 200 do 2000; garaż, w którym monety kupują ulepszenia (`--garage`, `--buy`); style muzyczne, mile na godzinę, układy klawiszy i tajne kody lakieru (`--music`, `--mph`, `--keys`, `--secret`); syreny radiowozu, karetki i wozu strażackiego. Wszystko to można ustawić na stronie **EXTRAS** ekranu startowego (Backspace na ekranie pojazdu). Pole kodu (⌨ w przeglądarce) przyjmuje kod mistrzostw, etapu, ducha, słowo lakieru, DAILY lub WEEKLY.
- **Dwanaście etapów pokazowych** — Wyselekcjonowane etapy o stałym układzie, pogodzie i porze dnia: wypisz je przez --showcase, przejedź jeden przez --showcase N lub otwórz wersję webową z ?showcase=N.

## Jak wypada na tle innych, szczerze

W listopadzie 2026 porównaliśmy TURBOCURSĘ z otwartoźródłowymi i komercyjnymi pseudo-trójwymiarowymi grami wyścigowymi, które udało nam się znaleźć. Fakty pochodzą z publicznych stron; oceny są nasze, a ponieważ sami napisaliśmy kod, czytaj je z tą świadomością.

- Gdzie wygrywa: licencja MIT i brak zasobów z jakiejkolwiek innej gry (Cannonball wymaga oryginalnych ROM-ów, a jego rdzeń libretro jest niekomercyjny; javascript-racer to mały samouczek), jedna baza kodu dla pulpitu i przeglądarki, 8 języków, plik binarny o rozmiarze około 2,5 MB i około 200 testów automatycznych.
- Pod względem trybów jest na równi z komercyjnymi retro wyścigówkami: kariera, mistrzostwa, trasy po krajach, wyzwania dnia i tygodnia, rajd, podzielony ekran dla 3–4 graczy, duchy, projektant etapów i dwanaście wyselekcjonowanych etapów.
- Gdzie przegrywa: obraz i grafika. Obraz bazowy to 640×400 skalowany w górę, a pojazdy to proste kształty, daleko od dopracowania Slipstream czy wyglądu 4K Horizon Chase.
- Gdzie przegrywa: dowody. Jeden autor i pierwsze wydanie w listopadzie 2026, bez zewnętrznych testerów, podczas gdy gry komercyjne mają tysiące recenzji graczy i lata strojenia.
- Gdzie przegrywa: etapy i muzyka. Większość etapów jest generowana z ziarna, podczas gdy tytuły komercyjne dostarczają dziesiątki ręcznie zaprojektowanych tras i skomponowane ścieżki dźwiękowe; nasza jest syntezowana i nigdy nie była słyszana na prawdziwych głośnikach.
- Brak powiązań z jakąkolwiek komercyjną grą lub marką, a żaden kod, zasoby ani znaki towarowe nie zostały skopiowane.

Audyt wersji 1.20.0 przeprowadził testy wrogich danych wejściowych na każdym etapie i klasie pojazdu i wykrył dwa prawdziwe błędy: widok mniejszy niż 16×10 pikseli powodował awarię renderera, a pozycja syreny równa NaN mogła uszkodzić miks stereo. Oba zostały naprawione i objęte testami.

Współtworzenie: zobacz CONTRIBUTING.md (zasady clean-room; mile widziane raporty z playtestów i ze starych Linuksów). Licencje zależności: THIRD_PARTY_LICENSES.md.

## Ograniczenia

- Kompilacji WebAssembly i natywnego wyjścia audio (`--features audio`, cpal) nie udało się zbudować ani przetestować w środowisku autora; logika, którą opakowują, jest objęta testami. Dźwięk syntezowany sprawdzono numerycznie, nie na słuch.
- Trasy są generowane: trudność zmienia się w zależności od ziarna (bot na 70% gazu kończy 60 z 60 etapów, na 55% również 60 z 60, ale z zaledwie 0,6 s zapasu).
- Nie jest kopią żadnej komercyjnej gry i nie ma z żadną związku.
- Szybkość: na maszynie autora natywna kompilacja release zajmuje około 13 ms na klatkę (99. percentyl 23 ms), więc wolniejsze maszyny mogą spadać poniżej 60 fps; wersji przeglądarkowej nie mierzono.
- Kraje: uwzględniono 196 (193 członków ONZ plus Watykan, Palestyna i Tajwan); barwy flag na samochodach są przybliżone, a nazwy krajów w menu są tylko po angielsku (selektor samochodów w sieci używa własnych przetłumaczonych nazw przeglądarki).
- Kariera: rywale są symulowani na podstawie czasu referencyjnego autopilota. Krzywą trudności sprawdzono za pomocą syntetycznych kierowców (tempo wzorcowe wygrywa brązowy puchar krajowy, przegrywa diamentowy Puchar Świata), a nie z prawdziwymi graczami, a stronę kariery w przeglądarce testowano tylko z silnikiem zastępczym.
- Poziomy trudności, 19 klas pojazdów, przeszkody i bonusy zostały wyważone wyłącznie z symulowanymi kierowcami i testami automatycznymi, nie z prawdziwymi graczami; kompromisy są wiarygodne, ale nie dostrojone. Sprite'y pojazdów to proste rysunki pikselowe, a baner punktu kontrolnego nadal pokazuje „+30” na każdym poziomie.
- Wersję przeglądarkową uruchomiono z prawdziwym silnikiem WebAssembly tylko w bezgłowym Chromium tutaj (nie na prawdziwych telefonach), natywne wyjście audio nigdy nie było słyszane na prawdziwym urządzeniu, a natywną obsługę gamepada (Linux `/dev/input/js0`) przetestowano tylko przez jej dekoder, nie z fizycznym padem; inne systemy nie mają jeszcze natywnego gamepada.
- Balans paliwa, policji, zwierząt, uszkodzeń i rywali rajdowych sprawdzono tylko z symulowanymi kierowcami, nie z prawdziwymi graczami.
- Zasady dotyczące miast, korków, objazdów i pojazdów uprzywilejowanych zostały wyważone i przetestowane tylko z symulowanymi kierowcami, nie z prawdziwymi graczami.
- Balans misji, toru próbnego i parkowania oraz progi odblokowań dostrojono tylko z symulowanymi kierowcami, nie z prawdziwymi graczami.
- Nowe wydarzenia i dodatki przetestowano tylko z symulowanymi kierowcami i kontrolami automatycznymi: dźwięku (style muzyczne, syreny) nie odsłuchano, niczego nie wypróbowano na fizycznym gamepadzie ani telefonie, balansu nie grali prawdziwi ludzie, a rankingi online nie są dołączone, bo wymagają serwera.
- Dwanaście etapów pokazowych celowo się różni, ale nikt poza autorem w nie nie grał. Porównanie z innymi grami opiera się na publicznych stronach internetowych przeczytanych w listopadzie 2026 i na naszych własnych testach: w tytuły komercyjne nie graliśmy.

## Licencja

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Grafika
Renderer programowy 640x400 (bez GPU, bez zależności): droga rzutowana segmentami, paralaksowe niebo ze słońcem/księżycem,
gwiazdy, chmury i grzbiety; mgiełka atmosferyczna; addytywne oświetlenie poświatą (lampy, tylne światła LED, płomienie turbo);
cząsteczki (kurz, iskry, płomienie); potok postprocessingu w `src/fx.rs`: radialne rozmycie prędkości, bloom, aberracja
chromatyczna, winieta, tone mapping ACES, gradacja kolorów dla każdego biomu, ziarno filmowe.
`cargo run --release --example bench` wypisuje koszt klatki.

## Generowanie fraktalne (`src/fractal.rs`)
Wszystko jest wyprowadzane z ziarna etapu przy starcie (bez zasobów):
- okresowy szum wartościowy, fBm i grzbietowe multifraktale;
- rekurencyjnie rozgałęziające się drzewa (liściaste, iglaste z samopodobnymi gałązkami, nagie), wstępnie wyrenderowane
  do sprite'ów z mipmapami; skały oświetlone z zaburzeniami fBm;
- wstęgi Mandelbrota (gładkie kolorowanie) jako banery punktów kontrolnych;
- mgławica fBm ze zniekształconą dziedziną, chmury fBm, kurtyny zórz fBm, pasma górskie grzbietowe z czapami śniegu;
- sama droga: zakręty, wzgórza i odcień gruntu są próbkami fBm, więc każda powtórka to nowa trasa.
`DUMP_GATE=0 cargo run --release --bin dump -- frames 1` renderuje pierwszy baner punktu kontrolnego.

## Tryby, dźwięk, ziarna
- **Versus (2 graczy, podzielony ekran):** `cargo run --release --features native --bin turbo -- --versus`
  P1 strzałki + spacja (turbo), P2 WASD + lewy Shift. Ten sam etap dla obu; wygrywa pierwszy na mecie. Web: `?versus`.
- **Etap dnia:** `-- --daily` (lub web `?daily`): to samo ziarno dla wszystkich w danym dniu UTC. `--seed N` / `?seed=N` dla stałego.
- **Dźwięk:** w pełni proceduralny (`src/audio.rs`): model silnika z biegami, wiatr, dudnienie poza drogą, syk turbo, efekty
  kolizji / punktu kontrolnego / mety, muzyka generatywna (skala dla każdego biomu, tempo podąża za prędkością). W przeglądarce startuje
  po pierwszym naciśnięciu klawisza lub dotknięciu (M = wycisz). Odtwarzanie natywne: `--features audio` (cpal; wymaga plików dev ALSA w Linuksie).
  `cargo run --release --bin dump -- frames 1` zapisuje też `frames/audio.wav` z przebiegu bota.
- Zasoby (fraktalne drzewa, tekstury nieba, banery Mandelbrota) są generowane raz, równolegle, i buforowane na potrzeby powtórek.
