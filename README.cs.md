[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · **Čeština** · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **TURBOCURSA**

Verze: 1.20.1 · Naposledy aktualizováno: 22. listopadu 2026

## Co to je

TURBOCURSA je pseudo-3D arkádové závody napsané v Rustu metodou clean-room: původní engine, grafika, hudba i název, bez kódu, zdrojů či ochranných známek z jakékoli existující hry. Vše, co vidíte a slyšíte, se generuje ze seedu: fraktální stromy, skály, mraky, mlhoviny, polární záře a mandelbrotovské transparenty kontrolních bodů, a také procedurální soundtrack a zvuk motoru. Jádrová knihovna nemá žádné runtime závislosti.

Devatenáct generovaných krajin: les, poušť, soumrak, kolosální světostromy, jejichž koruny se ztrácejí v mracích, červené vrstevnaté stolové hory, plovoucí ostrovy s vodopády a planetou s prstenci, zrcadlové jezero pod dvěma měsíci, tundra s polární září a padajícím sněhem, sopka s žilami lávy, fraktální sloup kouře a rekurzivní blesky, slunci zalitá propast s korály a řasami, kosmos s mlhovinou z Juliovy množiny a duhovou silnicí, neonová citadela ze Sierpińského pyramid a Mengerových bloků a zářící mycelová džungle. Každá etapa řetězí jednu klasickou a tři novější krajiny v pořadí podle seedu. Dalších šest světů, možných i nemožných: převrácený svět s druhým pohořím visícím z nebe, prismatická poušť pod spektrálními pásy polární záře, strojkový svět obřích otáčejících se ozubených kol, moře mraků, černá díra s gravitačně čočkovaným akrečním prstencem a fraktální kaňon z pruhovaných vrstev.

## Použití

- Nativně: `cargo run --release --features native --bin turbo` (přidejte `--versus` pro 2 hráče, `--daily` pro denní etapu, `--seed N` pro pevnou etapu, `--lang xx` pro jazyk).
- Web: `./build_web.sh` vytvoří jediný offline soubor `dist/turbocursa.html` (dotykové ovládání, výběr jazyka, osobní rekord). Parametry: `?versus`, `?daily`, `?seed=N`, `?lang=xx`.
- Ovládání: šipky nebo WASD, mezerník = turbo, Enter = opakovat, M = ztlumit. Hráč 2: WASD + levý Shift.
- Rozhraní a dokumentace: angličtina, rumunština, francouzština, italština, španělština, portugalština, němčina, maďarština. Text ve hře používá pixelové písmo; diakritika je vykreslena jako značka nad písmenem.
- Režimy: `--mode campaign|timetrial|endless|rush|collector|slalom|mirror|blackout|zen`, `--cpu` (závod proti počítačovému soupeři), `--versus` (2 hráči); web: `?mode=NAME`. Kariéra: `--career` (divize, ligy a poháry, s ukládáním)
- Demo: `--demo` nechá AI pilota projet každý režim na každé obtížnosti, etapu za etapou (vůz v demu je chráněný štítem a nespotřebovává palivo; nic se neukládá)
- Pauza: `Esc` pozastaví běžící etapu (Esc pokračuje, Enter restartuje); hra se také pozastaví, když okno ztratí fokus. `--calm` (nebo systémové nastavení omezeného pohybu v prohlížeči) odstraní třesení obrazovky a zmírní záblesky; `--help` a `--version` vypíšou volby.

## Herní režimy

- **Kampaň** — Poražte čas napříč čtyřmi generovanými krajinami; kontrolní body přidávají čas.
- **Časovka** — Žádný provoz, čas se počítá nahoru: dojeďte do cíle co nejrychleji.
- **Nekonečný** — Kola bez konce: každé kolo je zbrusu nová generovaná etapa, +25 s za každé.
- **Špička** — Trojnásobný provoz; každé předjetí vám přidá 0,8 sekundy.
- **Lov orbů** — Následujte plynoucí fraktální stopy orbů; každý přidá čas a komba.
- **Slalom mezi kruhy** — Projíždějte kruhy: každý průjezd zvyšuje násobitel komba, minutí stojí vteřinu.
- **Zvrat** — Řízení se šest sekund z každých čtrnácti překlopí do zrcadlového obrazu.
- **Zatemnění** — Tma: viditelný je jen kužel světlometů, krajina je pouhá pověst.
- **Zen** — Žádné hodiny, žádný provoz, žádné nehody: jen jízda nekonečnými krajinami.
- **Proti CPU** — Závod proti počítačem řízenému soupeři na stejné etapě, rozdělená obrazovka.
- **2 hráči** — Dva lidé, jedna etapa, rozdělená obrazovka: kdo dojede první do cíle, vyhrává.

## Kariéra

Spusťte s `--career` (web: `?mode=career`). Postup se ukládá automaticky (nativně soubor `~/.turbocursa_career`, v prohlížeči `localStorage`).
- **Divize** — Bronzová, Stříbrná, Zlatá, Platinová, Diamantová. Každá sezóna je liga o šesti kolech s 12 jezdci: první tři postupují nahoru, poslední tři sestupují; šampion Diamantové divize získá divokou kartu na Světový pohár.
- **Poháry s vyřazovacími koly** — Váš čas na kolo se porovnává se simulovanými soupeři, jejichž síla roste s pohárem a divizí; nejpomalejší jsou v každém kole vyřazeni (16 → 8 → 4 → finále v národním poháru; až 32 → 24 → 16 → 8 → 4 → finále na Světovém poháru).
- **Vícenásobná kvalifikace** — Dvě šance *repechage* v každém poháru: pokud vypadnete, nejlepší z vyřazených jedou znovu a první dva se vrátí.
- **Žebříček** — Dostaňte se do finále svého **národního poháru** a kvalifikujete se do **kontinentálního poháru**; dostaňte se do jeho finále pro **mezikontinentální pohár**; dostaňte se do jeho finále pro **Světový pohár**.
- **Každá země** — 196 zemí na šesti kontinentech; můžete se také přihlásit do národního poháru kterékoli jiné země (hostující poháry) a získat za každý trofej do vitríny s trofejemi.
- **Žebříčky** — světový žebříček 300 jezdců plus vy, žebříček národů, ligová tabulka a vaše statistiky.

## Vozy zemí

Každá země má vlastní závodní vůz: lakování z jejích národních barev (přibližné, původní grafika) s poznávací značkou a jízdní profil (maximální rychlost, zrychlení, přilnavost, 2–4 turbo nálože). Profil je rozpočet s nulovým součtem, takže žádná země nemá vůz jednoznačně lepší. Vyberte ho pomocí `--car RO` (nebo `--car random`), `?car=RO` na webu, nebo si prohlédněte všechny v kariérní Garáži; v kariéře se vůz vaší vlastní země používá automaticky.

## Obtížnost, vozidla, překážky a bonusy

- **5 úrovní obtížnosti** — Snadná, Normální, Těžká, Expertní, Šílená: škálují počáteční čas a bonusy kontrolních bodů (×2,0 … ×1,6), množství a rychlost provozu, kolik překážek a bonusů leží na silnici a kolik rychlosti stojí náraz. V kariéře úroveň také zesiluje či zeslabuje simulované soupeře.
- **19 tříd vozidel** pro váš vůz: sporťák, sedan, městské mikroauto, nákladní auto, kamion s návěsem (TIR), mopeda, motocykl, tříkolka, tuk-tuk, čtyřkolka, buggy, formule, rallye vůz, pick-up, dodávka, autobus, traktor, limuzína a monster truck. Každé si ponechává lakování a jízdní profil země a přidává vlastní kompromis: maximální rychlost, zrychlení, přilnavost, šířku, odolnost proti nárazu a čas. Dvoukolová vozidla jsou úzká, obratná a křehká; autobusy, traktory a monster trucky jsou široké a odolné; formule je nejrychlejší a nejkřehčí.
- **Smíšený provoz**: osobní auta, mikroauta, nákladní auta, kamiony s návěsem, autobusy, traktory, motorky a tříkolky; čím vyšší úroveň, tím více těžkých vozidel.
- **Na silnici**: překážky (kužely, olejové skvrny, zábrany, výmoly, kaluže, bláto) a bonusy (+4 s, extra turbo nálož, zvýšení rychlosti, štít, mince, zmrazení provozu, ×2 skóre). Aktivní efekty se zobrazují jako barevné pruhy pod hodinami.
- **Obrazovka výběru** na začátku každé hry: ← → vozidlo, ↑ ↓ obtížnost, Enter pro start, Backspace pro návrat k ní. `--class` / `--level` / `--nopick` (nativně) nebo `?class=…&level=…` / dva selektory (web) ji přeskočí; v kariéře použijte řádky *Obtížnost* / *Vozidlo* v hubu.

## Svět, systémy a nástroje

- **Počasí a povrchy** — 11 druhů počasí (jasno, déšť, bouře, mlha, sníh, sněhová bouře, písečná bouře, kroupy, náledí, vedro, popadávání popela) a 6 povrchů (asfalt, zamrzlé jezero, solná pláň, lávové pole, duny, bažina) mění přilnavost, viditelnost i vzhled; nechte je na Auto nebo je zvolte (`--weather`, `--surface`, `?weather=`, `?surface=`).
- **Den a noc** — svítání, den, soumrak nebo noc (`--time`, `?time=`), se světlomety, hvězdami a cvrčky.
- **Život u silnice** — mosty, tunely, viadukty a horské průsmyky; železniční přejezdy s vlaky; potulná zvířata; rampy a zrychlovací plošiny; policie, která stíhá překračovatele rychlosti (dopadení znamená diskvalifikaci).
- **Palivo a poškození** — palivo ubývá a čerpací stanice je doplňují; nárazy poškozují karoserii a motor (nižší maximální rychlost, pomalejší zrychlení, volnější řízení) a stanice je opravují.
- **Převodovka, pneumatiky a nastavení** — automatická nebo manuální převodovka (E / Q řadí, T přepíná); silniční, dešťové, sněhové a terénní pneumatiky a čtyři nastavení (vyvážené, sprint, přítlak, úsporné): `--tyre`, `--setup`.
- **Hodnost 0–999 a zodpovědná hra** — vaše hodnost roste se zkušenostmi a škáluje obtížnost (`--rank N` ji přepíše); počítá se denní série, připomínka po dlouhé relaci navrhne přestávku a upozornění sdělí, kdy je na dnes dost.
- **Odznaky a sbírky** — 25 odznaků a sbírka najetých tříd, počasí, povrchů, denních dob a zemí.
- **Denní výzva** — `--daily` / `?daily`: stejná etapa, vozidlo a podmínky pro všechny, s krátkým kódem výsledku pro porovnání.
- **Duch** — váš nejlepší průjezd etapou se přehrává jako azurový duch s časovým rozdílem (ukládá se do `~/.turbocursa_ghost_*` nebo `localStorage`; nejlepší na pevném seedu nebo v denní etapě).
- **Rallye** — `--rally` / `?mode=rally`: pět etap od úsvitu do noci s proměnlivým počasím a povrchem; poškození, palivo a opotřebení pneumatik se přenášejí; minuty v servisním parku se počítají proti vám; konečné pořadí se vyhodnotí proti 15 simulovaným posádkám.
- **Fotorežim** — P volná kamera (šipky ji pohybují), H zobrazí nebo skryje HUD, C uloží PNG (`turbocursa_photo_N.png`; v prohlížeči se stáhne).
- **Ovládání** — klávesnice, dotyková tlačítka, gamepad v prohlížeči (páčky nebo d-pad řídí, RT/A plyn, LT/B brzda, X turbo, Start potvrdit, Select zpět, LB/RB převodové stupně, Y manuál) a řízení náklonem na telefonech (tlačítko ⟲).
- **Přístupnost** — filtry pro barvoslepé (`--colorblind protan|deutan|tritan|contrast`), asistence, které drží v zatáčkách, vracejí vůz do středu a zmírňují zdi (`--assist 1..3`), pomalý režim (`--slow 70` = 70 % maximální rychlosti) a velké rozhraní (`--large`).
- **Zvuk** — procedurální motor s převodovými stupni, vítr, déšť, bouře, kroupy, sirény, houkačky vlaků, led, varovné pípnutí paliva, poškozený motor a zvířecí hlasy.
- **Návrhář etap a kódy** — `--design` (web: `?mode=design`): zvolte seed, režim, vozidlo, úroveň, počasí, povrch, denní dobu, čtyři krajiny, jak klikatá a kopcovitá je silnice a jak dlouhá; graf zobrazuje náhled silnice. Každá etapa má krátký kód `TCS1-…` s kontrolou překlepů: projeďte ji pomocí `--code CODE` nebo `?code=CODE`; dvanáct kurátorských etap s pevným rozložením: `--showcase` je vypíše, `--showcase N` jednu projede; ve webové verzi stiskněte L pro zobrazení a zkopírování odkazu.
- **Města a dopravní pravidla** — každá etapa protíná města s bulváry a ulicemi: fasády, chodníky, přechody pro chodce, semafory (zelená, žlutá, červená), chodci a rychlostní limit. Jízda na červenou, překročení rychlosti nebo nedání přednosti chodci přivolá policii (na Snadné se místo toho platí pokuta časem); srážka s chodcem stojí čas a poškození.
- **Zodpovědná jízda se vyplácí** — zastavení na červenou, dání přednosti, dodržování limitu a projetí města bez přestupku vynášejí skóre, čas a násobitel až x3 („GOOD DRIVER“, „CLEAN CITY“); jakýkoli přestupek sérii vynuluje. Vyplácí se i nechat předjet sanitku či hasičský vůz se zapnutou sirénou, blokování je přestupek.
- **Kolony, objížďky a RadarMap** — některé etapy mají dopravní zácpu: stojící frontu s klikatou mezerou, kterou se můžete protáhnout (vjetí do ní je náraz). Příjezdová cesta doprava před zácpou vede na volnou ulici; RadarMap s orientací dopředu v HUD ukazuje silnici před vámi, města, zácpu červeně, objížďku zeleně, semafory a čas projetí zácpy po hlavní silnici oproti výjezdu.
- **Záchranná vozidla a vrtulníky** — sanitky a hasičské vozy předjíždějí s blikajícími světly; místo nehody (vrtulník, který přistane na silnici, když se blížíte, sanitka a hasičský vůz) blokuje pravý pruh a levý nechává volný; dopravní vrtulník visí nad městy a zácpami.
- **Speciální vozidla na silnici i na obloze** — provoz sdílí 29 druhů: sanitka, hasičský vůz, sněžný pluh, odtahový vůz, silniční práce, zametací vůz, vůz na převoz hotovosti, školní autobus, taxi, vojenský nákladní vůz, zmrzlinářský vůz, traktor, popelářský vůz, městský autobus, cisterna s palivem, domíchávač betonu, poštovní dodávka, limuzína, karavan a kurýrní motocykl, plus devět letadel (dopravní letadlo, dvouplošník s transparentem, horkovzdušný balón, vzducholoď, doručovací dron, stíhací letouny, paragliding, letecká záchranka, UFO), která vrhají na silnici stín a nikdy s vámi nekolidují. Každé má vlastní vzhled a zvuk.
- **Mise, cvičiště, parkování** — vyzvedněte balík nebo cestujícího a doručte jej do zátoky před vypršením času; trasa má cvičiště (svah, slalomové kruhy, rampa) a parkoviště ohlášená portály, z nichž každé vyplácí bonus.
- **Odemykatelná služební vozidla** — policejní vůz (10 čistých měst), sanitka (8 doručení), hasičský vůz (3 denní výzvy a 4 bonusy z cvičiště či parkování), vrtulník (ostatní tři plus 7 denních výzev). Smějí porušovat dopravní pravidla, provoz jim dává přednost a vrtulník létá nad provozem a při malé rychlosti přistává.
- **Události a extra** — šampionáty o 7, 10 nebo 15 etapách a osmietapové turné po zemi (`--champ`, `--tour`, kód `TCC1-…`); týdenní výzva s měnícím se modifikátorem (`--weekly`); import a export ducha (`--ghost`, `--ghost-export`); viditelné pole 8–16 soupeřů se startovním roštem, obráceným roštem a kvalifikačním kolem (`--pack`, `--inverted`, `--qualify`); rozdělená obrazovka pro 3–4 hráče s doplněním CPU (`--players`); rozcestí trasy (rychlá vlevo, malebná vpravo) s vrtulníkem ukazujícím cestu; pronásledování s policejním vozem; řetěz předjetí v hodnotě 200 až 2000; garáž, kde mince kupují vylepšení (`--garage`, `--buy`); hudební styly, míle za hodinu, rozložení kláves a tajné kódy laku (`--music`, `--mph`, `--keys`, `--secret`); sirény pro policejní vůz, sanitku a hasičský vůz. To vše lze nastavit na stránce **EXTRAS** úvodní obrazovky (Backspace na obrazovce vozidla). Pole pro kód (⌨ v prohlížeči) tam přijme kód šampionátu, etapy, ducha, slovo laku, DAILY nebo WEEKLY.
- **Dvanáct vzorových etap** — Kurátorské etapy s pevným rozložením, počasím a denní dobou: vypíšete je pomocí --showcase, jednu projedete pomocí --showcase N, nebo otevřete webovou verzi s ?showcase=N.

## Jak si stojí, upřímně

V listopadu 2026 jsme TURBOCURSU porovnali s open-source i komerčními pseudo-3D závodními hrami, které jsme našli. Fakta pocházejí z veřejných stránek; hodnocení jsou naše, a protože jsme psali kód my, čtěte je s tímto vědomím.

- Kde vyhrává: licence MIT a žádné zdroje z jiné hry (Cannonball potřebuje původní ROM a jeho jádro libretro je nekomerční; javascript-racer je malý tutoriál), jedna kódová základna pro desktop i prohlížeč, 8 jazyků, binárka o velikosti asi 2,5 MB a asi 200 automatizovaných testů.
- V režimech je na úrovni komerčních retro závodů: kariéra, šampionáty, turné po zemích, denní a týdenní výzvy, rallye, rozdělená obrazovka pro 3–4 hráče, duchové, návrhář etap a dvanáct kurátorských etap.
- Kde prohrává: obraz a grafika. Základní obraz je 640×400 zvětšený a vozidla jsou jednoduché tvary, daleko od vybroušenosti Slipstreamu či 4K vzhledu Horizon Chase.
- Kde prohrává: důkazy. Jeden autor a první vydání v listopadu 2026, bez vnějších testerů, zatímco komerční hry mají tisíce recenzí hráčů a roky ladění.
- Kde prohrává: etapy a hudba. Většina etap je generována ze seedu, zatímco komerční tituly nabízejí desítky ručně navržených tratí a komponované soundtracky; naše je syntetizovaná a nikdy nebyla slyšet na skutečných reproduktorech.
- Není spojena s žádnou komerční hrou ani značkou a nebyl zkopírován žádný kód, zdroje ani ochranné známky.

Audit verze 1.20.0 provedl testy nepřátelskými vstupy přes každou etapu a třídu vozidel a našel dvě skutečné chyby: pohled menší než 16×10 pixelů shodil renderer a pozice sirény s hodnotou NaN mohla poškodit stereo mix. Obě jsou opraveny a pokryty testy.

Přispívání: viz CONTRIBUTING.md (pravidla clean-room; vítány jsou hlášení z playtestů a starých Linuxů). Licence závislostí: THIRD_PARTY_LICENSES.md.

## Omezení

- Build pro WebAssembly a nativní zvukový výstup (`--features audio`, cpal) nebylo možné v prostředí autora sestavit ani otestovat; logika, kterou obalují, je pokryta testy. Syntetizovaný zvuk byl ověřen numericky, ne sluchem.
- Tratě jsou generované: obtížnost se liší podle seedu (bot na 70 % plynu dokončí 60 z 60 etap, na 55 % také 60 z 60, ale jen s 0,6 s do rezervy).
- Není kopií žádné komerční hry a není s žádnou spojena.
- Rychlost: na autorově stroji trvá nativní release build asi 13 ms na snímek (99. percentil 23 ms), takže pomalejší stroje mohou klesnout pod 60 fps; webová verze nebyla změřena.
- Země: je zahrnuto 196 (193 členů OSN plus Vatikán, Palestina a Tchaj-wan); barvy vlajek na vozech jsou přibližné a názvy zemí v nabídkách jsou pouze anglicky (webový výběr vozu používá vlastní přeložené názvy prohlížeče).
- Kariéra: soupeři jsou simulováni z referenčního času autopilota. Křivka obtížnosti byla ověřena syntetickými řidiči (průměrné tempo vyhrává bronzový národní pohár, prohrává diamantový Světový pohár), ne skutečnými hráči, a webová stránka kariéry byla testována jen proti nahrazenému enginu.
- Úrovně obtížnosti, 19 tříd vozidel, překážky a bonusy byly vyváženy jen se simulovanými řidiči a automatizovanými testy, ne se skutečnými hráči; kompromisy jsou věrohodné, nikoli vyladěné. Sprity vozidel jsou jednoduché pixelové kresby a transparent kontrolního bodu stále ukazuje „+30“ na každé úrovni.
- Webová verze byla se skutečným enginem WebAssembly spuštěna jen v headless Chromiu zde (ne na skutečných telefonech), nativní zvukový výstup nebyl nikdy slyšet na skutečném zařízení a nativní podpora gamepadu (Linux `/dev/input/js0`) byla testována jen přes svůj dekodér, ne s fyzickým padem; jiné systémy zatím nativní gamepad nemají.
- Vyváženost paliva, policie, zvířat, poškození a rallye soupeřů byla ověřena jen se simulovanými řidiči, ne se skutečnými hráči.
- Pravidla měst, zácp, objížděk a záchranných vozidel byla vyvážena a testována jen se simulovanými řidiči, ne se skutečnými hráči.
- Vyváženost misí, cvičiště a parkování a prahy odemykání byly laděny jen se simulovanými řidiči, ne se skutečnými hráči.
- Nové události a extra byly testovány jen se simulovanými řidiči a automatizovanými kontrolami: zvuk (hudební styly, sirény) nebyl poslouchán, nic nebylo vyzkoušeno na fyzickém gamepadu ani telefonu, vyváženost nehráli skuteční lidé a online žebříčky nejsou zahrnuty, protože potřebují server.
- Dvanáct vzorových etap se záměrně liší, ale nikdo kromě autora je nehrál. Srovnání s jinými hrami se opírá o veřejné webové stránky přečtené v listopadu 2026 a o naše vlastní testy: komerční tituly jsme nehráli.

## Licence

MIT — Copyright (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Grafika
Softwarový renderer 640x400 (bez GPU, bez závislostí): silnice promítaná po segmentech, paralaxní obloha se sluncem/měsícem,
hvězdy, mraky a hřebeny; atmosférický opar; aditivní světelné záření (lampy, LED zadní světla, turbo plameny);
částice (prach, jiskry, plameny); postprocesní řetězec v `src/fx.rs`: radiální rozmazání rychlostí, bloom, chromatická
aberace, vinětace, tónové mapování ACES, gradace podle biomu, filmové zrno.
`cargo run --release --example bench` vypíše náklady snímku.

## Fraktální generování (`src/fractal.rs`)
Vše je odvozeno ze seedu etapy při spuštění (žádné zdroje):
- periodický hodnotový šum, fBm a hřebenové multifraktály;
- rekurzivně se větvící stromy (listnaté, jehličnaté větve se sebepodobnými větvičkami, holé stromy), předrenderované
  do mip-mapovaných spritů; skály osvětlené s fBm poruchami;
- mandelbrotovské stuhy (hladké zbarvení) jako transparenty kontrolních bodů;
- mlhovina z fBm s deformovanou doménou, mraky z fBm, polární zář jako opony z fBm, hřebenová pohoří se sněhovými čepicemi;
- samotná silnice: zatáčky, kopce a tón země jsou vzorky fBm, takže každý nový pokus je nová trať.
`DUMP_GATE=0 cargo run --release --bin dump -- frames 1` vykreslí první transparent kontrolního bodu.

## Režimy, zvuk, seedy
- **Versus (2 hráči, rozdělená obrazovka):** `cargo run --release --features native --bin turbo -- --versus`
  P1 šipky + mezerník (turbo), P2 WASD + levý Shift. Stejná etapa pro oba; kdo dojede první do cíle, vyhrává. Web: `?versus`.
- **Denní etapa:** `-- --daily` (nebo web `?daily`): stejný seed pro všechny v rámci dne UTC. `--seed N` / `?seed=N` pro pevný.
- **Zvuk:** plně procedurální (`src/audio.rs`): model motoru s převodovkou, vítr, hukot mimo silnici, syčení turba, efekty
  nárazu / kontrolního bodu / cíle, generativní hudba (stupnice podle biomu, tempo sleduje rychlost). V prohlížeči se spustí
  po prvním stisku klávesy nebo klepnutí (M = ztlumit). Nativní přehrávání: `--features audio` (cpal; na Linuxu vyžaduje soubory ALSA dev).
  `cargo run --release --bin dump -- frames 1` také zapíše `frames/audio.wav` z běhu bota.
- Zdroje (fraktální stromy, textury oblohy, mandelbrotovské transparenty) se generují jednou, paralelně, a ukládají se do mezipaměti pro opakování.
