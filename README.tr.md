[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · **Türkçe** · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

# **TURBOCURSA**

Sürüm: 1.20.1 · Son güncelleme: 22 Kasım 2026

## Nedir

TURBOCURSA, Rust ile yazılmış, sıfırdan (clean-room) geliştirilmiş bir sözde 3B (pseudo-3D) arcade yarış oyunudur: özgün motor, görsel, müzik ve ad; mevcut hiçbir oyundan kod, varlık veya ticari marka alınmamıştır. Gördüğünüz ve duyduğunuz her şey bir tohum değerinden (seed) üretilir: fraktal ağaçlar, kayalar, bulutlar, bulutsular, kutup ışıkları ve Mandelbrot kontrol noktası pankartları; ayrıca prosedürel bir müzik ve motor sesi. Çekirdek kütüphanenin çalışma zamanı bağımlılığı yoktur.

On dokuz üretilmiş manzara: orman, çöl, alacakaranlık, tepeleri bulutların içinde kaybolan devasa dünya ağaçları, kırmızı katmanlı mesalar, şelaleli yüzen adalar ve halkalı bir gezegen, çift aylı aynasal bir göl, yağan karlı bir kutup ışığı tundrası, lav damarlı bir yanardağ, fraktal bir duman sütunu ve özyinelemeli yıldırım, mercanlı ve deniz yosunlu güneş ışığına boğulmuş bir uçurum, Julia kümesi bulutsulu ve gökkuşağı yollu bir kozmos, Sierpinski piramitleri ve Menger bloklarından oluşan bir neon kale ve parlayan bir mantar misel ormanı. Her etap, tohuma bağlı bir sırayla bir klasik ve üç yeni manzarayı art arda dizer. Olası ve imkânsız altı dünya daha: gökten sarkan ikinci bir dağ silsilesi olan ters çevrilmiş bir dünya, tayf renkli kutup ışığı bantları altında bir prizma çölü, dönen dev dişlilerden oluşan bir saat mekanizması dünyası, bir bulut denizi, merceklenmiş bir birikim halkasına sahip bir karadelik ve bantlı katmanlardan oluşan fraktal bir kanyon.

## Kullanım

- Yerel: `cargo run --release --features native --bin turbo` (2 oyuncu için `--versus`, günlük etap için `--daily`, sabit bir etap için `--seed N`, dil için `--lang xx` ekleyin).
- Web: `./build_web.sh`, çevrimdışı tek bir dosya olan `dist/turbocursa.html` dosyasını üretir (dokunmatik kontroller, dil seçici, kişisel rekor). Parametreler: `?versus`, `?daily`, `?seed=N`, `?lang=xx`.
- Kontroller: oklar veya WASD, Boşluk = turbo, Enter = yeniden dene, M = sesi kapat. 2. oyuncu: WASD + Sol Shift.
- Arayüz ve belgeler: English, Română, Français, Italiano, Español, Português, Deutsch, Magyar. Oyun içi metinlerde piksel yazı tipi kullanılır; aksanlar harfin üzerinde bir işaret olarak çizilir.
- Modlar: `--mode campaign|timetrial|endless|rush|collector|slalom|mirror|blackout|zen`, `--cpu` (bilgisayar rakibiyle yarış), `--versus` (2 oyuncu); web: `?mode=NAME`. Kariyer: `--career` (divizyonlar, ligler ve kupalar; kaydedilir)
- Demo: `--demo`, bir yapay zekâ pilotunun her zorlukta, her modda, etap etap sürmesini sağlar (demo aracı korumalıdır ve yakıt harcamaz; hiçbir şey kaydedilmez)
- Duraklatma: `Esc` çalışan bir etabı duraklatır (Esc devam ettirir, Enter yeniden başlatır); pencere odağı kaybedince oyun da duraklar. `--calm` (veya tarayıcıda sistemin azaltılmış hareket ayarı) ekran sarsıntısını kaldırır ve parlamaları yumuşatır; `--help` ve `--version` seçenekleri listeler.

## Oyun modları

- **Kampanya** — Dört üretilmiş manzara boyunca zamana karşı yarışın; kontrol noktaları süre ekler.
- **Zamana Karşı** — Trafik yok, saat ileri sayar: olabildiğince hızlı bitirin.
- **Sonsuz** — Sonsuza kadar tur: her tur yepyeni üretilmiş bir etaptır, her biri +25 sn.
- **Yoğun Saat** — Üç kat trafik; her sollama size 0,8 saniye kazandırır.
- **Küre Avı** — Akan fraktal küre izlerini takip edin; her küre süre ve kombo ekler.
- **Halka Slalomu** — Halkalardan geçin: her geçiş kombo çarpanını artırır, kaçırılan halka bir saniye götürür.
- **Tersine Çevirme** — Her on dört saniyenin altısında direksiyon ayna görüntüsüne döner.
- **Karartma** — Karanlık: yalnızca far konisi görünür, manzara bir söylentiden ibarettir.
- **Zen** — Saat yok, trafik yok, kaza yok: yalnızca sonsuz manzaralar boyunca sürün.
- **CPU'ya Karşı** — Aynı etapta, bölünmüş ekranda bilgisayar kontrollü bir rakiple yarışın.
- **2 Oyuncu** — İki insan, tek etap, bölünmüş ekran: bitişe ilk ulaşan kazanır.

## Kariyer

`--career` ile çalıştırın (web: `?mode=career`). İlerleme otomatik olarak kaydedilir (yerel olarak `~/.turbocursa_career` dosyasına, tarayıcıda `localStorage` içine).
- **Divizyonlar** — Bronz, Gümüş, Altın, Platin, Elmas. Her sezon, 12 sürücülü altı maçlık bir ligdir: ilk üç yükselir, son üç düşer; Elmas şampiyonu bir Dünya Kupası joker hakkı kazanır.
- **Eleme turlu kupalar** — Tur süreniz, gücü kupa ve lige göre artan simüle edilmiş rakiplerle karşılaştırılır; her turda en yavaşlar elenir (ulusal kupada 16 → 8 → 4 → final; Dünya Kupası'nda 32'ye kadar 32 → 24 → 16 → 8 → 4 → final).
- **Çoklu eleme şansı** — Kupa başına iki *repechage* (ikinci şans) hakkı: elenirseniz, elenenlerin en iyileri yeniden yarışır ve ilk ikisi geri döner.
- **Merdiven** — **Kıtasal kupanıza** katılmak için **ulusal kupanızın** finaline ulaşın; **kıtalararası kupa** için onun finaline; **Dünya Kupası** için de o finale ulaşın.
- **Her ülke** — Altı kıtada 196 ülke; ayrıca başka herhangi bir ülkenin ulusal kupasına da katılabilir (konuk kupalar) ve her biri için kupa dolabına bir kupa ekleyebilirsiniz.
- **Sıralamalar** — 300 sürücü artı sizden oluşan bir dünya sıralaması, bir ülkeler sıralaması, lig tablosu ve istatistikleriniz.

## Ülke arabaları

Her ülkenin kendi yarış arabası vardır: ulusal renklerinden boyanmış bir kaplama (yaklaşık, özgün çizim), bir plaka ve bir sürüş profili (azami hız, ivmelenme, yol tutuş, 2-4 turbo şarjı). Profil sıfır toplamlı bir bütçedir, dolayısıyla hiçbir ülkenin kesin olarak daha iyi bir arabası yoktur. `--car RO` (veya `--car random`) ile, web'de `?car=RO` ile seçin ya da kariyer Garajı'nda hepsine göz atın; kariyerde kendi ülkenizin arabası otomatik olarak kullanılır.

## Zorluk, araçlar, engeller ve bonuslar

- **5 zorluk seviyesi** — Kolay, Normal, Zor, Uzman, Çılgın: başlangıç saatini ve kontrol noktası bonuslarını (×2,0 … ×1,6), trafiğin miktarını ve hızını, yolda kaç engel ve bonus bulunacağını ve bir kazanın ne kadar hıza mal olacağını ölçeklendirirler. Kariyer modunda seviye ayrıca simüle edilmiş rakipleri daha güçlü veya daha zayıf yapar.
- Arabanız için **19 araç sınıfı**: spor araba, sedan, şehir mikro arabası, kamyon, yarı römorklu tır (TIR), moped, motosiklet, üç tekerlekli (trike), tuk-tuk, dört tekerlekli (quad), buggy, formül aracı, ralli aracı, pikap, minibüs, otobüs, traktör, limuzin ve canavar kamyon. Her biri ülkenin kaplamasını ve sürüş profilini korur ve kendine özgü bir denge ekler: azami hız, ivmelenme, yol tutuş, genişlik, çarpışma dayanıklılığı ve saat. İki tekerlekliler dar, çevik ve kırılgandır; otobüsler, traktörler ve canavar kamyonlar geniş ve sağlamdır; formül aracı en hızlı ve en kırılgan olandır.
- **Karışık trafik**: arabalar, mikro arabalar, kamyonlar, yarı römorklu tırlar, otobüsler, traktörler, motosikletler ve üç tekerlekliler; seviye yükseldikçe ağır araçlar artar.
- **Yolda**: engeller (huniler, yağ lekeleri, bariyerler, çukurlar, su birikintileri, çamur) ve bonuslar (+4 sn, ek turbo şarjı, hız artışı, kalkan, jetonlar, trafiği dondurma, ×2 skor). Etkin etkiler, saatin altında renkli çubuklar olarak görünür.
- Her oyunun başında **seçim ekranı**: ← → araç, ↑ ↓ zorluk, başlamak için Enter, ona geri dönmek için Backspace. `--class` / `--level` / `--nopick` (yerel) veya `?class=…&level=…` / iki seçici (web) bunu atlar; kariyer modunda merkezin *Zorluk* / *Araç* satırlarını kullanın.

## Dünya, sistemler ve araçlar

- **Hava durumu ve yüzeyler** — 11 hava durumu (açık, yağmur, fırtına, sis, kar, tipi, kum fırtınası, dolu, kara buz, sıcak hava dalgası, kül yağışı) ve 6 yüzey (asfalt, donmuş göl, tuz düzlüğü, lav tarlası, kum tepeleri, bataklık) yol tutuşu, görüş mesafesini ve görünümü değiştirir; Otomatik'te bırakın veya kendiniz seçin (`--weather`, `--surface`, `?weather=`, `?surface=`).
- **Gece ve gündüz** — şafak, gündüz, alacakaranlık veya gece (`--time`, `?time=`); farlar, yıldızlar ve cırcır böcekleriyle.
- **Yol kenarında yaşam** — köprüler, tüneller, viyadükler ve dağ geçitleri; trenli hemzemin geçitler; dolaşan hayvanlar; rampalar ve hızlandırma pedleri; hız yapanları kovalayan polis (yakalanmak diskalifiye demektir).
- **Yakıt ve hasar** — yakıt azalır, istasyonlar onu doldurur; kazalar gövdeye ve motora hasar verir (daha düşük azami hız, daha yavaş ivmelenme, gevşek direksiyon) ve istasyonlar onları onarır.
- **Vites kutusu, lastikler ve ayar** — otomatik veya manuel vites kutusu (E / Q ile vites değiştirilir, T geçiş yapar); yol, yağmur, kar ve arazi lastikleri ile dört ayar (dengeli, sprint, aerodinamik basınç, ekonomi): `--tyre`, `--setup`.
- **0–999 derece ve sorumlu oyun** — derecesi deneyimle yükselir ve zorluğu ölçeklendirir (geçersiz kılmak için `--rank N`); günlük seri sayılır, uzun bir oturumdan sonra bir hatırlatma mola önerir ve bir bildirim bugünlük yeterli olduğunu söyler.
- **Rozetler ve koleksiyonlar** — 25 rozet ve sürülen sınıfların, hava durumlarının, yüzeylerin, günün saatlerinin ve ülkelerin bir koleksiyonu.
- **Günlük meydan okuma** — `--daily` / `?daily`: herkes için aynı etap, araç ve koşullar; karşılaştırmak için kısa bir sonuç kodu.
- **Hayalet** — bir etaptaki en iyi koşunuz, zaman farkıyla birlikte camgöbeği bir hayalet olarak yeniden oynatılır (`~/.turbocursa_ghost_*` veya `localStorage` içine kaydedilir; sabit bir tohumda veya günlük etapta en iyi).
- **Ralli** — `--rally` / `?mode=rally`: şafaktan geceye, değişen hava durumu ve yüzeyle beş etap; hasar, yakıt ve lastik aşınması sonraki etaplara taşınır; servis parkı dakikaları aleyhinize sayılır; son sıralama 15 simüle edilmiş ekibe karşı hesaplanır.
- **Fotoğraf modu** — P serbest kamera (oklar onu hareket ettirir), H HUD'u gösterir veya gizler, C bir PNG kaydeder (`turbocursa_photo_N.png`; tarayıcıda indirilir).
- **Kontroller** — klavye, dokunmatik düğmeler, tarayıcıda oyun kumandası (analog çubuklar veya yön tuşu direksiyonu çevirir, RT/A gaz, LT/B fren, X turbo, Start giriş, Select geri, LB/RB vitesler, Y manuel) ve telefonlarda eğim ile direksiyon (⟲ düğmesi).
- **Erişilebilirlik** — renk körlüğü filtreleri (`--colorblind protan|deutan|tritan|contrast`), virajları tutan, arabayı yeniden ortalayan ve duvarları yumuşatan yardımcılar (`--assist 1..3`), yavaş mod (`--slow 70` = azami hızın %70'i) ve büyük arayüz (`--large`).
- **Ses** — vitesli prosedürel motor, rüzgâr, yağmur, fırtına, dolu, sirenler, tren kornaları, buz, yakıt uyarı bipi, hasarlı motor ve hayvan sesleri.
- **Etap tasarımcısı ve kodlar** — `--design` (web: `?mode=design`): tohumu, modu, aracı, seviyeyi, hava durumunu, yüzeyi, günün saatini, dört manzarayı, yolun ne kadar virajlı ve engebeli olduğunu ve uzunluğunu seçin; bir grafik yolu önizler. Her etabın yazım hatası denetimli kısa bir `TCS1-…` kodu vardır: `--code CODE` veya `?code=CODE` ile sürün; sabit düzenli on iki seçilmiş etap: `--showcase` bunları listeler, `--showcase N` birini sürer; web sürümünde onu göstermek ve bir bağlantı kopyalamak için L tuşuna basın.
- **Şehirler ve trafik kuralları** — her etap bulvarları ve sokaklarıyla şehirlerden geçer: cepheler, kaldırımlar, yaya geçitleri, trafik ışıkları (yeşil, sarı, kırmızı), yayalar ve bir hız sınırı. Kırmızı ışıkta geçmek, hız yapmak veya yayaya yol vermemek polisi çağırır (Kolay'da bunun yerine bir ceza süreden düşer); bir yayaya çarpmak süreye ve hasara mal olur.
- **Sorumlu sürüş karşılığını verir** — kırmızı ışıkta durmak, yol vermek, sınıra uymak ve bir şehri ihlalsiz geçmek skor, süre ve x3'e kadar bir çarpan kazandırır ("İYİ SÜRÜCÜ", "TEMİZ ŞEHİR"); herhangi bir ihlal seriyi sıfırlar. Sireni açık bir ambulansın veya itfaiye aracının sollamasına izin vermek de kazandırır, onu engellemek ihlaldir.
- **Sıkışıklıklar, yan yollar ve RadarMap** — bazı etaplarda trafik sıkışıklığı vardır: aralarından süzülebileceğiniz kıvrımlı bir boşluğu olan duran bir kuyruk (içine dalmak bir kazadır). Sıkışıklıktan önce sağdaki bir bağlantı yolu sizi boş bir sokağa çıkarır; HUD'daki yön yukarı RadarMap önünüzdeki yolu, şehirleri, kırmızıyla sıkışıklığı, yeşille yan yolu, trafik ışıklarını ve ana yoldaki sıkışıklığı geçme süresini çıkışla karşılaştırmalı olarak gösterir.
- **Acil durum araçları ve helikopterler** — ambulanslar ve itfaiye araçları çakar ışıklarla sollar; bir kaza yeri (yaklaştıkça yola inen bir helikopter, bir ambulans ve bir itfaiye aracı) sağ şeridi kapatır ve soldakini açık bırakır; bir trafik helikopteri şehirlerin ve sıkışıklıkların üzerinde asılı durur.
- **Yolda ve gökyüzünde özel araçlar** — trafiği 29 tür paylaşır: ambulans, itfaiye aracı, kar küreme aracı, çekici, yol çalışması, süpürge aracı, para nakil aracı, okul otobüsü, taksi, ordu kamyonu, dondurma aracı, traktör, çöp kamyonu, şehir otobüsü, yakıt tankeri, beton mikseri, posta aracı, limuzin, karavan ve kurye motosikleti; artı yola gölge düşüren ve size asla çarpmayan dokuz hava aracı (yolcu uçağı, pankart çeken çift kanatlı uçak, sıcak hava balonu, zeplin, teslimat drone'u, savaş uçakları, yamaç paraşütü, hava ambulansı, UFO). Her birinin kendine özgü bir görünümü ve sesi vardır.
- **Görevler, deneme alanı, park** — bir paket veya bir yolcu alın ve saat dolmadan önce yerine teslim edin; rotada bir deneme alanı (eğim, slalom halkaları, bir rampa) ve portallarla duyurulan, her biri bonus ödeyen otoparklar bulunur.
- **Açılabilir hizmet araçları** — polis arabası (10 temiz şehir), ambulans (8 teslimat), itfaiye aracı (3 günlük meydan okuma ve 4 deneme alanı veya park bonusu), helikopter (diğer üçü artı 7 günlük meydan okuma). Trafik kurallarını çiğneyebilirler, trafik onlara yol verir ve helikopter trafiğin üzerinden uçar ve yavaşlayınca iner.
- **Etkinlikler ve ekstralar** — 7, 10 veya 15 etaplı şampiyonalar ve bir ülkenin sekiz etaplı turu (`--champ`, `--tour`, kod `TCC1-…`); dönüşümlü bir değiştiricisi olan haftalık meydan okuma (`--weekly`); hayalet içe ve dışa aktarma (`--ghost`, `--ghost-export`); bir başlangıç ızgarası, ters ızgara ve sıralama turuyla 8–16 rakipten oluşan görünür bir grup (`--pack`, `--inverted`, `--qualify`); CPU dolgulu 3–4 oyunculu bölünmüş ekran (`--players`); helikopterin yolu gösterdiği yol ayrımları (solda hızlı, sağda manzaralı); polis arabasıyla bir takip; 200'den 2000'e kadar değerinde bir sollama zinciri; jetonların yükseltmeler satın aldığı bir garaj (`--garage`, `--buy`); müzik stilleri, mph, tuş düzenleri ve gizli boya kodları (`--music`, `--mph`, `--keys`, `--secret`); polis arabası, ambulans ve itfaiye aracı için sirenler. Bunların hepsi başlangıç ekranının **EXTRAS** sayfasından ayarlanabilir (araç ekranında Backspace). Orada bir kod alanı (tarayıcıda ⌨) bir şampiyonluk, etap, hayalet, boya sözcüğü, DAILY veya WEEKLY kabul eder.
- **On iki vitrin etabı** — Sabit düzeni, hava durumu ve günün saati olan seçilmiş etaplar: --showcase ile listeleyin, --showcase N ile birini sürün veya web sürümünü ?showcase=N ile açın.

## Dürüstçe karşılaştırma

TURBOCURSA'yı Kasım 2026'da bulabildiğimiz açık kaynaklı ve ticari sözde 3B yarış oyunlarıyla karşılaştırdık. Olgular herkese açık sayfalardan gelir; yargılar bize aittir ve kodu biz yazdığımız için bunları bu göz önünde bulundurarak okuyun.

- Üstün olduğu yerler: MIT lisansı ve başka hiçbir oyundan varlık yok (Cannonball özgün ROM'ları gerektirir ve libretro çekirdeği ticari değildir; javascript-racer küçük bir öğreticidir), masaüstü ve tarayıcı için tek bir kod tabanı, 8 dil, yaklaşık 2,5 MB'lık bir ikili dosya ve yaklaşık 200 otomatik test.
- Modlar açısından ticari retro yarış oyunlarıyla aynı seviyededir: kariyer, şampiyonalar, ülke turları, günlük ve haftalık meydan okumalar, ralli, 3–4 oyunculu bölünmüş ekran, hayaletler, bir etap tasarımcısı ve on iki seçilmiş etap.
- Kaybettiği yerler: görüntü ve sanat. Temel görüntü 640×400'dür ve büyütülür, araçlar basit şekillerdir; Slipstream'in cilasından veya Horizon Chase'in 4K görünümünden uzaktır.
- Kaybettiği yerler: kanıt. Tek bir yazar ve Kasım 2026'da ilk sürüm, dış oyun test edicisi yok; oysa ticari oyunların binlerce oyuncu yorumu ve yıllara yayılan ince ayarı vardır.
- Kaybettiği yerler: etaplar ve müzik. Etapların çoğu bir tohumdan üretilir, oysa ticari oyunlar düzinelerce elle tasarlanmış pist ve bestelenmiş film müzikleriyle gelir; bizimki sentezlenmiştir ve gerçek hoparlörlerde hiç dinlenmemiştir.
- Hiçbir ticari oyun veya markayla bağlantısı yoktur ve hiçbir kod, varlık veya ticari marka kopyalanmamıştır.

1.20.0 sürümünün denetimi, her etap ve araç sınıfı üzerinde düşmanca girdi testleri yürüttü ve iki gerçek hata buldu: 16×10 pikselden küçük bir görünüm oluşturucuyu çökertiyordu ve NaN bir siren konumu stereo karışımı bozabiliyordu. İkisi de düzeltildi ve testlerle kapsandı.

Katkıda bulunmak için: bkz. CONTRIBUTING.md (clean-room kuralları; oyun testi ve eski Linux raporları memnuniyetle karşılanır). Bağımlılık lisansları: THIRD_PARTY_LICENSES.md.

## Sınırlar

- WebAssembly sürümü ve yerel ses çıkışı (`--features audio`, cpal) yazım ortamında derlenemedi veya sınanamadı; sardıkları mantık testlerle kapsanmaktadır. Sentezlenen ses kulakla değil, sayısal olarak denetlenmiştir.
- Pistler üretilir: zorluk tohuma göre değişir (%70 gazda bir bot 60 etabın 60'ını bitirir, %55'te de 60'ın 60'ını, ancak yalnızca 0,6 sn payla).
- Hiçbir ticari oyunun kopyası değildir ve hiçbiriyle bağlantısı yoktur.
- Hız: yazım makinesinde yerel bir release derlemesi kare başına yaklaşık 13 ms sürer (99. yüzdelik dilim 23 ms), bu nedenle daha yavaş makineler 60 fps'nin altına düşebilir; tarayıcı sürümü ölçülmemiştir.
- Ülkeler: 196 ülke dahildir (193 BM üyesi artı Vatikan, Filistin ve Tayvan); arabalardaki bayrak renkleri yaklaşıktır ve menülerdeki ülke adları yalnızca İngilizcedir (web araç seçici tarayıcının kendi çevrilmiş adlarını kullanır).
- Kariyer: rakipler otopilotun referans süresinden simüle edilir. Zorluk eğrisi gerçek oyuncularla değil, yapay sürücülerle denetlendi (eşit tempo bronz ulusal kupayı kazanır, elmas Dünya Kupası'nı kaybeder) ve tarayıcı kariyer sayfası yalnızca taklit edilmiş bir motorla sınandı.
- Zorluk seviyeleri, 19 araç sınıfı, engeller ve bonuslar yalnızca simüle edilmiş sürücülerle ve otomatik testlerle dengelendi, gerçek oyuncularla değil; dengeler makul ama ince ayar yapılmamıştır. Araç sprite'ları basit piksel çizimleridir ve kontrol noktası pankartı her seviyede hâlâ "+30" yazar.
- Tarayıcı sürümü, gerçek WebAssembly motoruyla burada yalnızca başsız (headless) Chromium'da çalıştırıldı (gerçek telefonlarda değil), yerel ses çıkışı gerçek bir cihazda hiç dinlenmedi ve yerel oyun kumandası desteği (Linux `/dev/input/js0`) fiziksel bir kumandayla değil, yalnızca kod çözücüsü üzerinden sınandı; diğer sistemlerde henüz yerel oyun kumandası yoktur.
- Yakıt, polis, hayvanlar, hasar ve ralli rakiplerinin dengesi yalnızca simüle edilmiş sürücülerle denetlendi, gerçek oyuncularla değil.
- Şehir, sıkışıklık, yan yol ve acil durum aracı kuralları yalnızca simüle edilmiş sürücülerle dengelendi ve sınandı, gerçek oyuncularla değil.
- Görev, deneme alanı ve park dengesi ile açma eşikleri yalnızca simüle edilmiş sürücülerle ayarlandı, gerçek oyuncularla değil.
- Yeni etkinlikler ve ekstralar yalnızca simüle edilmiş sürücülerle ve otomatik denetimlerle sınandı: ses (müzik stilleri, sirenler) dinlenmedi, fiziksel bir oyun kumandasında veya telefonda hiçbir şey denenmedi, denge gerçek insanlar tarafından oynanmadı ve çevrimiçi skor tabloları sunucu gerektirdiğinden dahil değildir.
- On iki vitrin etabı kasıtlı olarak farklıdır, ancak yazar dışında kimse onları oynamadı. Diğer oyunlarla karşılaştırma, Kasım 2026'da okunan herkese açık web sayfalarına ve kendi testlerimize dayanır: ticari oyunları oynamadık.

## Lisans

MIT — Telif hakkı (c) 2026 Alexandru-Ionuț Chiuță (Alexio).

## Grafikler
640x400 yazılım oluşturucu (GPU yok, bağımlılık yok): parça parça yansıtılmış yol, güneş/ay ile paralaks gökyüzü,
yıldızlar, bulutlar ve sırtlar; atmosferik pus; toplamsal parıltı aydınlatması (lambalar, LED stop lambaları, turbo alevleri);
parçacıklar (toz, kıvılcım, alev); `src/fx.rs` içinde son işlem hattı: radyal hız bulanıklığı, bloom, kromatik
sapma, vinyet, ACES ton eşleme, biyom başına renk derecelendirme, film greni.
`cargo run --release --example bench` kare maliyetini yazdırır.

## Fraktal üretim (`src/fractal.rs`)
Hepsi, başlangıçta etap tohumundan türetilir (varlık yok):
- periyodik değer gürültüsü, fBm ve sırtlı çokfraktallar;
- özyinelemeli dallanan ağaçlar (geniş yapraklı, öz benzer dalcıklı iğne yapraklı yapraklar, çıplak ağaçlar), mip-haritalı
  sprite'lara önceden işlenmiş; fBm ile bozulmuş aydınlatılmış kayalar;
- kontrol noktası pankartları olarak Mandelbrot şeritleri (yumuşak renklendirme);
- alan bükümlü fBm bulutsusu, fBm bulutları, fBm kutup ışığı perdeleri, karlı zirveli sırtlı dağ silsileleri;
- yolun kendisi: virajlar, tepeler ve zemin tonu fBm örnekleridir, dolayısıyla her yeniden deneme yeni bir pisttir.
`DUMP_GATE=0 cargo run --release --bin dump -- frames 1` ilk kontrol noktası pankartını işler.

## Modlar, ses, tohumlar
- **Versus (2 oyuncu, bölünmüş ekran):** `cargo run --release --features native --bin turbo -- --versus`
  1. oyuncu oklar + Boşluk (turbo), 2. oyuncu WASD + Sol Shift. İkisi için aynı etap; bitişe ilk ulaşan kazanır. Web: `?versus`.
- **Günlük etap:** `-- --daily` (veya web `?daily`): bir UTC gününde herkes için aynı tohum. Sabit bir etap için `--seed N` / `?seed=N`.
- **Ses:** tamamen prosedürel (`src/audio.rs`): vitesli motor modeli, rüzgâr, arazi dışı gürültüsü, turbo tıslaması, çarpma /
  kontrol noktası / bitiş efektleri, üretken müzik (biyom başına gam, tempo hızı izler). Tarayıcıda
  ilk tuş basışında veya dokunuşta başlar (M = sesi kapat). Yerel oynatma: `--features audio` (cpal; Linux'ta ALSA geliştirme dosyaları gerekir).
  `cargo run --release --bin dump -- frames 1` ayrıca bot koşusundan `frames/audio.wav` yazar.
- Varlıklar (fraktal ağaçlar, gökyüzü dokuları, Mandelbrot pankartları) paralel olarak bir kez üretilir ve yeniden denemeler için önbelleğe alınır.
