[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · **Slovenčina** · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **TURBOCURSA**

Verzia: 1.20.1 · Posledná aktualizácia: 22. novembra 2026

## Čo to je

TURBOCURSA je pseudo-3D arkádová pretekárska hra napísaná v jazyku Rust metódou „clean-room“: pôvodný engine, grafika, hudba aj názov, bez kódu, zdrojov či ochranných známok z akejkoľvek existujúcej hry. Všetko, čo vidíte a počujete, sa generuje zo seedu: fraktálne stromy, skaly, oblaky, hmloviny, polárna žiara a mandelbrotove bannery kontrolných bodov, ako aj procedurálny soundtrack a zvuk motora. Základná knižnica nemá žiadne závislosti počas behu.

Devätnásť generovaných krajín: les, púšť, súmrak, kolosálne svetové stromy, ktorých koruny sa skrývajú v oblakoch, červené vrstvené stolové hory, plávajúce ostrovy s vodopádmi a planétou s prstencami, zrkadlové jazero pod dvoma mesiacmi, tundra s polárnou žiarou a padajúcim snehom, sopka s lávovými žilami, fraktálny stĺp dymu a rekurzívne blesky, slnkom zaliata priepasť s koralmi a riasami, kozmos s hmlovinou Juliovej množiny a dúhovou cestou, neónová citadela zo Sierpińskeho pyramíd a Mengerových blokov a žiariaca džungľa mycélia. Každá etapa spája jednu klasickú a tri novšie krajiny v poradí určenom seedom. Ďalších šesť svetov, možných aj nemožných: obrátený svet s druhým pohorím visiacim z oblohy, prizmatická púšť pod spektrálnymi pásmi polárnej žiary, hodinový svet obrovských otáčajúcich sa ozubených kolies, more oblakov, čierna diera so šošovkovo skresleným akrečným prstencom a fraktálny kaňon pásikavých vrstiev.

## Použitie

- Natívne: `cargo run --release --features native --bin turbo` (pridajte `--versus` pre 2 hráčov, `--daily` pre dennú etapu, `--seed N` pre pevnú etapu, `--lang xx` pre jazyk).
- Web: `./build_web.sh` vytvorí jeden offline súbor `dist/turbocursa.html` (dotykové ovládanie, výber jazyka, osobný rekord). Parametre: `?versus`, `?daily`, `?seed=N`, `?lang=xx`.
- Ovládanie: šípky alebo WASD, medzerník = turbo, Enter = opakovať, M = stlmiť zvuk. Hráč 2: WASD + ľavý Shift.
- Rozhranie a dokumentácia: English, Română, Français, Italiano, Español, Português, Deutsch, Magyar. Text v hre používa pixelové písmo; diakritika sa kreslí ako značka nad písmenom.
- Režimy: `--mode campaign|timetrial|endless|rush|collector|slalom|mirror|blackout|zen`, `--cpu` (preteky proti počítačovému súperovi), `--versus` (2 hráči); web: `?mode=NAME`. Kariéra: `--career` (divízie, ligy a poháre, ukladá sa)
- Demo: `--demo` nechá AI pilota jazdiť každý režim na každej obtiažnosti, etapu za etapou (demo auto je chránené a nespotrebúva palivo; nič sa neukladá)
- Pauza: `Esc` pozastaví bežiacu etapu (Esc pokračuje, Enter reštartuje); hra sa pozastaví aj vtedy, keď okno stratí fokus. `--calm` (alebo systémové nastavenie zníženého pohybu v prehliadači) odstráni otrasy obrazovky a zmierni záblesky; `--help` a `--version` vypíšu voľby.

## Herné režimy

- **Kampaň** — Poraziť čas cez štyri generované krajiny; kontrolné body pridávajú čas.
- **Časovka** — Žiadna premávka, hodiny počítajú nahor: dokončite čo najrýchlejšie.
- **Nekonečný** — Nekonečné kolá: každé kolo je celkom nová generovaná etapa, +25 s za každé.
- **Špička** — Trojnásobná premávka; každé predbehnutie vám kúpi 0,8 sekundy.
- **Lov gúľ** — Sledujte plynúce fraktálne stopy gúľ; každá pridá čas a kombo.
- **Slalom cez kruhy** — Prejdite cez kruhy: každý prechod zvýši násobiteľ komba, minutie stojí sekundu.
- **Zrkadlenie** — Riadenie sa na šesť sekúnd z každých štrnástich prevráti do zrkadlového obrazu.
- **Zatmenie** — Tma: viditeľný je len kužeľ svetlometov, krajina je len povesť.
- **Zen** — Bez hodín, bez premávky, bez nehôd: len jazdite nekonečnými krajinami.
- **Proti CPU** — Pretekajte proti počítačom riadenému súperovi na rovnakej etape, rozdelená obrazovka.
- **2 hráči** — Dvaja ľudia, jedna etapa, rozdelená obrazovka: kto dorazí do cieľa prvý, vyhráva.

## Kariéra

Spustite s `--career` (web: `?mode=career`). Postup sa ukladá automaticky (natívne súbor `~/.turbocursa_career`, v prehliadači `localStorage`).
- **Divízie** — Bronzová, Strieborná, Zlatá, Platinová, Diamantová. Každá sezóna je liga so šiestimi hracími dňami a 12 jazdcami: prví traja postupujú vyššie, poslední traja klesajú nižšie; šampión Diamantovej divízie získa voľnú kartu na Svetový pohár.
- **Poháre s vylučovacími kolami** — Váš čas kola sa porovnáva so simulovanými súpermi, ktorých sila rastie s pohárom a divíziou; najpomalší vypadnú v každom kole (16 → 8 → 4 → finále v národnom pohári; až 32 → 24 → 16 → 8 → 4 → finále vo Svetovom pohári).
- **Viaceré kvalifikácie** — Dve šance (*repechage*) na pohár: ak vypadnete, najlepší z vyradených pretekajú znova a prví dvaja sa vrátia.
- **Rebrík** — Dostaňte sa do finále svojho **národného pohára**, aby ste sa kvalifikovali do svojho **kontinentálneho pohára**; dostaňte sa do jeho finále na **interkontinentálny pohár**; dostaňte sa do tohto finále na **Svetový pohár**.
- **Každá krajina** — 196 krajín na šiestich kontinentoch; môžete vstúpiť aj do národného pohára ktorejkoľvek inej krajiny (hosťovské poháre) a získať trofej za každý z nich do vitríny s trofejami.
- **Rebríčky** — svetový rebríček 300 jazdcov plus vy, rebríček národov, tabuľka ligy a vaše štatistiky.

## Autá krajín

Každá krajina má svoje vlastné pretekárske auto: náter v národných farbách (približný, pôvodná grafika) s evidenčným číslom a jazdný profil (maximálna rýchlosť, zrýchlenie, priľnavosť, 2–4 turbo nálože). Profil je rozpočet s nulovým súčtom, takže žiadna krajina nemá prísne lepšie auto. Vyberte si ho pomocou `--car RO` (alebo `--car random`), `?car=RO` na webe, alebo si prezrite všetky v garáži kariéry; v kariére sa automaticky používa auto vašej vlastnej krajiny.

## Obtiažnosť, vozidlá, prekážky a bonusy

- **5 úrovní obtiažnosti** — Ľahká, Normálna, Ťažká, Expertná, Šialená: škálujú štartovacie hodiny a bonusy kontrolných bodov (×2,0 … ×1,6), množstvo a rýchlosť premávky, koľko prekážok a bonusov leží na ceste a koľko rýchlosti stojí náraz. V režime kariéry úroveň zároveň robí simulovaných súperov silnejšími alebo slabšími.
- **19 tried vozidiel** pre vaše auto: športové auto, sedan, mestské mikroauto, nákladiak, návesová súprava (TIR), moped, motocykel, trojkolka, tuk-tuk, štvorkolka, bugina, formula, rally auto, pick-up, dodávka, autobus, traktor, limuzína a monster truck. Každá si zachováva náter a jazdný profil krajiny a pridáva vlastný kompromis: maximálna rýchlosť, zrýchlenie, priľnavosť, šírka, odolnosť pri nárazoch a hodiny. Dvojkolesové vozidlá sú úzke, obratné a krehké; autobusy, traktory a monster trucky sú široké a odolné; formula je najrýchlejšia a najkrehkejšia.
- **Zmiešaná premávka**: autá, mikroautá, nákladiaky, návesové súpravy, autobusy, traktory, motocykle a trojkolky; čím vyššia úroveň, tým viac ťažkých vozidiel.
- **Na ceste**: prekážky (kužele, olejové škvrny, zábrany, výtlky, mláky, blato) a bonusy (+4 s, extra turbo nálož, zrýchlenie, štít, mince, zmrazenie premávky, ×2 skóre). Aktívne efekty sa zobrazujú ako farebné pruhy pod hodinami.
- **Obrazovka výberu** na začiatku každej hry: ← → vozidlo, ↑ ↓ obtiažnosť, Enter pre štart, Backspace pre návrat k nej. `--class` / `--level` / `--nopick` (natívne) alebo `?class=…&level=…` / dva selektory (web) ju preskočia; v režime kariéry použite riadky *Obtiažnosť* / *Vozidlo* v centre.

## Svet, systémy a nástroje

- **Počasie a povrchy** — 11 druhov počasia (jasno, dážď, búrka, hmla, sneh, snehová búrka, piesočná búrka, krupobitie, poľadovica, horúčava, popol) a 6 povrchov (asfalt, zamrznuté jazero, soľná pláň, lávové pole, duny, rašelinisko) menia priľnavosť, viditeľnosť a vzhľad; nechajte ich na Auto alebo ich vyberte (`--weather`, `--surface`, `?weather=`, `?surface=`).
- **Deň a noc** — svitanie, deň, súmrak alebo noc (`--time`, `?time=`), so svetlometmi, hviezdami a cvrčkami.
- **Život popri ceste** — mosty, tunely, viadukty a horské priesmyky; železničné priecestia s vlakmi; túlajúce sa zvieratá; rampy a turbo plošiny; polícia, ktorá naháňa rýchlo idúcich (chytenie znamená diskvalifikáciu).
- **Palivo a poškodenie** — palivo ubúda a čerpacie stanice ho dopĺňajú; nárazy poškodzujú karosériu a motor (nižšia maximálna rýchlosť, pomalšie zrýchlenie, voľnejšie riadenie) a stanice ich opravujú.
- **Prevodovka, pneumatiky a nastavenie** — automatická alebo manuálna prevodovka (E / Q radenie, T prepína); cestné, dažďové, snehové a terénne pneumatiky a štyri nastavenia (vyvážené, šprint, prítlak, úsporné): `--tyre`, `--setup`.
- **Poradie 0–999 a zodpovedná hra** — vaše poradie rastie so skúsenosťami a škáluje obtiažnosť (`--rank N` pre prepísanie); počíta sa séria dní, pripomienka navrhne prestávku po dlhej relácii a oznámenie povie, kedy je na dnes dosť.
- **Odznaky a zbierky** — 25 odznakov a zbierka tried, počasí, povrchov, dennej doby a krajín, v ktorých ste jazdili.
- **Denná výzva** — `--daily` / `?daily`: rovnaká etapa, vozidlo a podmienky pre všetkých, s krátkym kódom výsledku na porovnanie.
- **Duch** — váš najlepší beh na etape sa prehráva ako azúrový duch s časovým rozdielom (ukladá sa do `~/.turbocursa_ghost_*` alebo `localStorage`; najlepší na pevnom seede alebo dennej etape).
- **Rely** — `--rally` / `?mode=rally`: päť etáp od úsvitu do noci s meniacim sa počasím a povrchom; poškodenie, palivo a opotrebovanie pneumatík sa prenášajú; minúty v servisnom parku sa počítajú v neprospech; konečné poradie sa vypočíta voči 15 simulovaným posádkam.
- **Fotorežim** — P voľná kamera (šípky ju posúvajú), H zobrazí alebo skryje HUD, C uloží PNG (`turbocursa_photo_N.png`; v prehliadači sa stiahne).
- **Ovládanie** — klávesnica, dotykové tlačidlá, gamepad v prehliadači (páčky alebo d-pad riadia, RT/A plyn, LT/B brzda, X turbo, Start potvrdiť, Select späť, LB/RB prevodové stupne, Y manuál) a riadenie nakláňaním na telefónoch (tlačidlo ⟲).
- **Prístupnosť** — filtre pre farboslepých (`--colorblind protan|deutan|tritan|contrast`), asistencie, ktoré držia zákruty, vracajú auto do stredu a zmäkčujú steny (`--assist 1..3`), pomalý režim (`--slow 70` = 70 % maximálnej rýchlosti) a veľké rozhranie (`--large`).
- **Zvuk** — procedurálny motor s prevodovými stupňami, vietor, dážď, búrka, krupobitie, sirény, húkačky vlakov, ľad, varovné pípnutie paliva, poškodený motor a zvuky zvierat.
- **Dizajnér etáp a kódy** — `--design` (web: `?mode=design`): vyberte seed, režim, vozidlo, úroveň, počasie, povrch, dennú dobu, štyri krajiny, ako je cesta zákrutová a kopcovitá a ako dlho trvá; graf zobrazí náhľad cesty. Každá etapa má krátky kód s kontrolou preklepov `TCS1-…`: jazdite ju s `--code CODE` alebo `?code=CODE`; dvanásť vybraných etáp s pevným rozložením: `--showcase` ich vypíše, `--showcase N` odjazdí jednu; vo webovej verzii stlačte L na zobrazenie a skopírovanie odkazu.
- **Mestá a dopravné pravidlá** — každá etapa prechádza mestami s bulvármi a ulicami: fasády, chodníky, priechody pre chodcov, semafory (zelená, žltá, červená), chodci a rýchlostný limit. Prejazd na červenú, prekročenie rýchlosti alebo nedanie prednosti chodcovi privolá políciu (na Ľahkej pokuta stojí čas); zrážka s chodcom stojí čas a poškodenie.
- **Zodpovedná jazda sa vypláca** — zastavenie na červenú, dávanie prednosti, dodržiavanie limitu a prejdenie mesta bez priestupku prinášajú skóre, čas a násobiteľ až x3 („GOOD DRIVER“, „CLEAN CITY“); každý priestupok sériu vynuluje. Pustiť pred seba sanitku alebo hasičské auto s pustenou sirénou sa tiež vypláca, blokovanie je priestupok.
- **Zápchy, obchádzky a RadarMap** — niektoré etapy majú dopravnú zápchu: stojaci rad s kľukatou medzerou, ktorou sa dá preplaziť (vrazenie do neho je náraz). Pripájací pruh vpravo pred zápchou vedie na voľnú ulicu; RadarMap v HUD s orientáciou v smere jazdy zobrazuje cestu vpredu, mestá, zápchu červenou, obchádzku zelenou, semafory a čas prejazdu zápchou po hlavnej ceste oproti výjazdu.
- **Záchranné vozidlá a vrtuľníky** — sanitky a hasičské autá predbiehajú s blikajúcimi svetlami; miesto nehody (vrtuľník, ktorý pristane na ceste, keď sa priblížite, sanitka a hasičské auto) blokuje pravý pruh a ľavý nechá voľný; dopravný vrtuľník krúži nad mestami a zápchami.
- **Špeciálne vozidlá na ceste aj na oblohe** — premávku zdieľa 29 druhov: sanitka, hasičské auto, snehový pluh, odťahovka, cestné práce, zametacie auto, vozidlo na prepravu peňazí, školský autobus, taxi, vojenský nákladiak, zmrzlinárske auto, traktor, smetiarske auto, mestský autobus, cisterna s palivom, domiešavač betónu, poštová dodávka, limuzína, karavan a kuriérsky motocykel, plus deväť lietadiel (dopravné lietadlo, dvojplošník s transparentom, teplovzdušný balón, vzducholoď, dodávací dron, stíhačky, padákový klzák, letecká záchranka, UFO), ktoré vrhajú tieň na cestu a nikdy sa s vami nezrazia. Každé má vlastný vzhľad a zvuk.
- **Misie, cvičisko, parkovanie** — vyzdvihnite balík alebo cestujúceho a doručte ho na stanovište skôr, ako vyprší čas; trať má cvičisko (svah, slalomové kruhy, rampa) a parkoviská ohlásené portálmi, z ktorých každé vypláca bonus.
- **Odomykateľné služobné vozidlá** — policajné auto (10 čistých miest), sanitka (8 doručení), hasičské auto (3 denné výzvy a 4 bonusy z cvičiska alebo parkovania), vrtuľník (ostatné tri plus 7 denných výziev). Smú porušovať dopravné pravidlá, premávka im uvoľňuje cestu a vrtuľník letí nad premávkou a pri nízkej rýchlosti pristáva.
- **Udalosti a doplnky** — šampionáty o 7, 10 alebo 15 etapách a osemetapové turné po krajine (`--champ`, `--tour`, kód `TCC1-…`); týždenná výzva s meniacim sa modifikátorom (`--weekly`); import a export ducha (`--ghost`, `--ghost-export`); viditeľné pole 8–16 súperov so štartovou mriežkou, obrátenou mriežkou a kvalifikačným kolom (`--pack`, `--inverted`, `--qualify`); rozdelená obrazovka pre 3–4 hráčov s doplnením CPU (`--players`); rázcestia na trati (rýchla vľavo, malebná vpravo) s vrtuľníkom ukazujúcim smer; naháňačka s policajným autom; reťaz predbehnutí v hodnote 200 až 2000; garáž, kde mince kupujú vylepšenia (`--garage`, `--buy`); hudobné štýly, mph, rozloženia klávesov a tajné kódy náteru (`--music`, `--mph`, `--keys`, `--secret`); sirény pre policajné auto, sanitku a hasičské auto. To všetko možno nastaviť na stránke **EXTRAS** úvodnej obrazovky (Backspace na obrazovke vozidla). Pole na kód tam (⌨ v prehliadači) prijíma šampionát, etapu, ducha, slovo náteru, DAILY alebo WEEKLY.
- **Dvanásť vybraných etáp** — Vybrané etapy s pevným rozložením, počasím a dennou dobou: vypíšte ich pomocou --showcase, jazdite jednu pomocou --showcase N alebo otvorte webovú verziu s ?showcase=N.

## Ako si stojí, úprimne

V novembri 2026 sme porovnali TURBOCURSA s open-source aj komerčnými pseudo-3D pretekárskymi hrami, ktoré sme dokázali nájsť. Fakty pochádzajú z verejných stránok; hodnotenia sú naše, a keďže sme napísali kód my, čítajte ich s týmto vedomím.

- Kde víťazí: licencia MIT a žiadne zdroje z akejkoľvek inej hry (Cannonball potrebuje originálne ROM a jeho jadro libretro je nekomerčné; javascript-racer je malý tutoriál), jedna kódová základňa pre desktop a prehliadač, 8 jazykov, binárka s veľkosťou okolo 2,5 MB a okolo 200 automatizovaných testov.
- V režimoch je na úrovni komerčných retro pretekárskych hier: kariéra, šampionáty, turné po krajinách, denné a týždenné výzvy, rely, rozdelená obrazovka pre 3–4 hráčov, duchovia, dizajnér etáp a dvanásť vybraných etáp.
- Kde prehráva: obraz a grafika. Základný obraz je 640×400 zväčšený a vozidlá sú jednoduché tvary, ďaleko od vyladenosti Slipstreamu alebo 4K vzhľadu Horizon Chase.
- Kde prehráva: dôkaz. Jeden autor a prvé vydanie v novembri 2026, bez externých testerov, kým komerčné hry majú tisíce recenzií hráčov a roky ladenia.
- Kde prehráva: etapy a hudba. Väčšina etáp sa generuje zo seedu, zatiaľ čo komerčné tituly dodávajú desiatky ručne navrhnutých tratí a skomponované soundtracky; naša je syntetizovaná a nikdy nebola počuť na skutočných reproduktoroch.
- Nie je prepojená so žiadnou komerčnou hrou ani značkou a nebol skopírovaný žiadny kód, zdroje ani ochranné známky.

Audit verzie 1.20.0 spustil testy so zlomyseľným vstupom nad každou etapou a triedou vozidla a našiel dve skutočné chyby: zobrazenie menšie ako 16×10 pixelov zhodilo renderer a pozícia sirény s hodnotou NaN mohla poškodiť stereo mix. Obe sú opravené a pokryté testami.

Príspevky: pozrite CONTRIBUTING.md (pravidlá clean-room; vítané sú hlásenia z testovania hry a zo starých Linuxov). Licencie závislostí: THIRD_PARTY_LICENSES.md.

## Obmedzenia

- Zostavenie WebAssembly a natívny zvukový výstup (`--features audio`, cpal) nebolo možné v autorskom prostredí zostaviť ani otestovať; logika, ktorú obaľujú, je pokrytá testami. Syntetizovaný zvuk bol skontrolovaný numericky, nie sluchom.
- Trate sú generované: obtiažnosť sa líši podľa seedu (bot na 70 % plynu dokončí 60 zo 60 etáp, na 55 % tiež 60 zo 60, ale len s 0,6 s rezervou).
- Nie je kópiou žiadnej komerčnej hry a nie je s nijakou prepojená.
- Rýchlosť: na autorskom stroji trvá natívny release build približne 13 ms na snímku (99. percentil 23 ms), takže pomalšie stroje môžu klesnúť pod 60 fps; webová verzia nebola meraná.
- Krajiny: zahrnutých je 196 (193 členov OSN plus Vatikán, Palestína a Taiwan); farby vlajok na autách sú približné a názvy krajín v ponukách sú len v angličtine (webový výber auta používa vlastné preložené názvy prehliadača).
- Kariéra: súperi sa simulujú z referenčného času autopilota. Krivka obtiažnosti bola skontrolovaná so syntetickými jazdcami (priemerné tempo vyhráva bronzový národný pohár, prehráva diamantový Svetový pohár), nie so skutočnými hráčmi, a webová stránka kariéry bola testovaná len proti nahradenému engineu.
- Úrovne obtiažnosti, 19 tried vozidiel, prekážky a bonusy boli vyvážené len so simulovanými jazdcami a automatizovanými testami, nie so skutočnými hráčmi; kompromisy sú vierohodné, nie vyladené. Sprity vozidiel sú jednoduché pixelové kresby a banner kontrolného bodu stále hlása „+30“ na každej úrovni.
- Webová verzia bola spustená so skutočným enginom WebAssembly len v headless Chromiu tu (nie na skutočných telefónoch), natívny zvukový výstup nebol nikdy počuť na skutočnom zariadení a natívna podpora gamepadu (Linux `/dev/input/js0`) bola testovaná len cez svoj dekodér, nie s fyzickým padom; iné systémy zatiaľ nemajú natívny gamepad.
- Vyváženie paliva, polície, zvierat, poškodenia a súperov v rely bolo skontrolované len so simulovanými jazdcami, nie so skutočnými hráčmi.
- Pravidlá miest, zápch, obchádzok a záchranných vozidiel boli vyvážené a testované len so simulovanými jazdcami, nie so skutočnými hráčmi.
- Vyváženie misií, cvičiska a parkovania a prahy odomykania boli ladené len so simulovanými jazdcami, nie so skutočnými hráčmi.
- Nové udalosti a doplnky boli testované len so simulovanými jazdcami a automatizovanými kontrolami: zvuk (hudobné štýly, sirény) nebol počúvaný, nič sa neskúšalo na fyzickom gamepade ani telefóne, vyváženie nehrali skutoční ľudia a online rebríčky nie sú zahrnuté, pretože potrebujú server.
- Dvanásť vybraných etáp sa zámerne líši, ale okrem autora ich nikto nehral. Porovnanie s inými hrami stojí na verejných webových stránkach prečítaných v novembri 2026 a na našich vlastných testoch: komerčné tituly sme nehrali.

## Licencia

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Grafika
Softvérový renderer 640x400 (bez GPU, bez závislostí): cesta premietaná po segmentoch, paralaxná obloha so slnkom/mesiacom,
hviezdy, oblaky a hrebene; atmosférická hmla; aditívne žiarivé osvetlenie (lampy, LED zadné svetlá, turbo plamene);
častice (prach, iskry, plamene); post pipeline v `src/fx.rs`: radiálne rozmazanie rýchlosti, bloom, chromatická
aberácia, vinetácia, tónové mapovanie ACES, gradácia podľa biómu, filmové zrno.
`cargo run --release --example bench` vypíše cenu snímky.

## Fraktálna generácia (`src/fractal.rs`)
Všetko sa odvodzuje zo seedu etapy pri štarte (bez zdrojov):
- periodický hodnotový šum, fBm a hrebeňové multifraktály;
- rekurzívne vetvené stromy (listnaté, ihličnaté vetvy so sebapodobnými vetvičkami, holé stromy), vopred vykreslené
  do mip-mapovaných spritov; osvetlené skaly narušené fBm;
- Mandelbrotove pásy (hladké zafarbenie) ako bannery kontrolných bodov;
- hmlovina fBm s deformovanou doménou, oblaky fBm, závesy polárnej žiary fBm, hrebeňové pohoria so zasneženými vrcholmi;
- samotná cesta: zákruty, kopce a tón zeme sú vzorky fBm, takže každý ďalší pokus je nová trať.
`DUMP_GATE=0 cargo run --release --bin dump -- frames 1` vykreslí prvý banner kontrolného bodu.

## Režimy, zvuk, seedy
- **Versus (2 hráči, rozdelená obrazovka):** `cargo run --release --features native --bin turbo -- --versus`
  P1 šípky + medzerník (turbo), P2 WASD + ľavý Shift. Rovnaká etapa pre oboch; kto dorazí do cieľa prvý, vyhráva. Web: `?versus`.
- **Denná etapa:** `-- --daily` (alebo web `?daily`): rovnaký seed pre všetkých v jeden deň UTC. `--seed N` / `?seed=N` pre pevnú.
- **Zvuk:** plne procedurálny (`src/audio.rs`): model motora s prevodovkou, vietor, dunenie mimo cesty, syčanie turba, efekty nárazu /
  kontrolného bodu / cieľa, generatívna hudba (stupnica podľa biómu, tempo sleduje rýchlosť). V prehliadači sa spustí pri
  prvom stlačení klávesu alebo ťuknutí (M = stlmiť). Natívne prehrávanie: `--features audio` (cpal; na Linuxe potrebuje vývojárske súbory ALSA).
  `cargo run --release --bin dump -- frames 1` tiež zapíše `frames/audio.wav` z behu bota.
- Zdroje (fraktálne stromy, textúry oblohy, Mandelbrotove bannery) sa generujú raz, paralelne, a ukladajú sa do cache pre opakované pokusy.
