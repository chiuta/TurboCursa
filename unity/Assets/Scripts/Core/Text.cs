namespace TurboCursa
{
    /// <summary>All interface texts. Columns: en, ro, fr, it, es, pt, de, hu.</summary>
    public static class Text
    {
        public static int Lang;
        public static readonly string[] Names = { "English", "Română", "Français", "Italiano", "Español", "Português", "Deutsch", "Magyar" };

        public static readonly string[][] Table =
        {
            new[] { "Campaign", "Campanie", "Campagne", "Campagna", "Campaña", "Campanha", "Kampagne", "Hadjárat" },
            new[] { "Time trial", "Contracronometru", "Contre-la-montre", "Cronometro", "Contrarreloj", "Contrarrelógio", "Zeitfahren", "Időfutam" },
            new[] { "Endless", "Fără sfârșit", "Sans fin", "Senza fine", "Sin fin", "Sem fim", "Endlos", "Végtelen" },
            new[] { "Rush hour", "Ora de vârf", "Heure de pointe", "Ora di punta", "Hora punta", "Hora de ponta", "Stoßzeit", "Csúcsforgalom" },
            new[] { "Collector", "Colecționar", "Collectionneur", "Collezionista", "Coleccionista", "Colecionador", "Sammler", "Gyűjtő" },
            new[] { "Slalom", "Slalom", "Slalom", "Slalom", "Eslalon", "Slalom", "Slalom", "Szlalom" },
            new[] { "Mirror", "Oglindă", "Miroir", "Specchio", "Espejo", "Espelho", "Spiegel", "Tükör" },
            new[] { "Blackout", "Pană de curent", "Panne de courant", "Blackout", "Apagón", "Apagão", "Stromausfall", "Áramszünet" },
            new[] { "Zen", "Zen", "Zen", "Zen", "Zen", "Zen", "Zen", "Zen" },
            new[] { "Versus (2 players)", "Versus (2 jucători)", "Duel (2 joueurs)", "Sfida (2 giocatori)", "Versus (2 jugadores)", "Versus (2 jogadores)", "Versus (2 Spieler)", "Párbaj (2 játékos)" },
            new[] { "Daily stage", "Etapa zilei", "Étape du jour", "Tappa del giorno", "Etapa del día", "Etapa do dia", "Tagesetappe", "Napi szakasz" },
            new[] { "Chase", "Urmărire", "Poursuite", "Inseguimento", "Persecución", "Perseguição", "Verfolgung", "Üldözés" },
            new[] { "Until sunrise", "Până la răsărit", "Jusqu'à l'aube", "Fino all'alba", "Hasta el amanecer", "Até ao amanhecer", "Bis Sonnenaufgang", "Napkeltéig" },
            new[] { "Faleza", "Faleza", "Faleza", "Faleza", "Faleza", "Faleza", "Faleza", "Faleza" },
            new[] { "Faleza duel", "Duel Faleza", "Duel Faleza", "Duello Faleza", "Duelo Faleza", "Duelo Faleza", "Faleza-Duell", "Faleza párbaj" },
            new[] { "Vortex arena", "Arena vârtejurilor", "Arène des tourbillons", "Arena dei vortici", "Arena de remolinos", "Arena dos redemoinhos", "Wirbelarena", "Örvényaréna" },
            new[] { "Arena for 2", "Arenă în 2", "Arène à 2", "Arena in 2", "Arena para 2", "Arena para 2", "Arena zu zweit", "Aréna ketten" },
            new[] { "Rooftop escape", "Evadare pe acoperișuri", "Fuite sur les toits", "Fuga sui tetti", "Fuga por los tejados", "Fuga nos telhados", "Flucht über die Dächer", "Szökés a tetőkön" },
            new[] { "Escape for 2", "Evadare în 2", "Fuite à 2", "Fuga in 2", "Fuga para 2", "Fuga para 2", "Flucht zu zweit", "Szökés ketten" },
            // 19
            new[] { "↑ ↓ choose · Enter start · L language · M sound", "↑ ↓ alege · Enter start · L limba · M sunet", "↑ ↓ choisir · Entrée jouer · L langue · M son", "↑ ↓ scegli · Invio gioca · L lingua · M audio", "↑ ↓ elegir · Intro jugar · L idioma · M sonido", "↑ ↓ escolher · Enter jogar · L idioma · M som", "↑ ↓ wählen · Enter Start · L Sprache · M Ton", "↑ ↓ választ · Enter indít · L nyelv · M hang" },
            new[] { "Enter: again · Esc: menu", "Enter: din nou · Esc: meniu", "Entrée : rejouer · Échap : menu", "Invio: ancora · Esc: menu", "Intro: otra vez · Esc: menú", "Enter: outra vez · Esc: menu", "Enter: nochmal · Esc: Menü", "Enter: újra · Esc: menü" },
            new[] { "Paused", "Pauză", "Pause", "Pausa", "Pausa", "Pausa", "Pause", "Szünet" },
            new[] { "Place", "Locul", "Place", "Posizione", "Puesto", "Lugar", "Platz", "Helyezés" },
            new[] { "Time", "Timp", "Temps", "Tempo", "Tiempo", "Tempo", "Zeit", "Idő" },
            new[] { "Points", "Puncte", "Points", "Punti", "Puntos", "Pontos", "Punkte", "Pontok" },
            new[] { "CLOSE!", "LA MILIMETRU!", "DE JUSTESSE !", "PER UN PELO!", "¡POR POCO!", "POR POUCO!", "KNAPP!", "HAJSZÁL!" },
            new[] { "You win!", "Ai câștigat!", "Gagné !", "Hai vinto!", "¡Ganaste!", "Ganhaste!", "Gewonnen!", "Nyertél!" },
            new[] { "You lose", "Ai pierdut", "Perdu", "Hai perso", "Has perdido", "Perdeste", "Verloren", "Vesztettél" },
            new[] { "Fuel", "Benzină", "Carburant", "Benzina", "Gasolina", "Combustível", "Sprit", "Üzemanyag" },
            new[] { "Thief", "Hoțul", "Voleur", "Ladro", "Ladrón", "Ladrão", "Dieb", "Tolvaj" },
            new[] { "Player", "Jucătorul", "Joueur", "Giocatore", "Jugador", "Jogador", "Spieler", "Játékos" },
            new[] { "Shells", "Scoici", "Coquillages", "Conchiglie", "Conchas", "Conchas", "Muscheln", "Kagylók" },
            new[] { "Jumps", "Sărituri", "Sauts", "Salti", "Saltos", "Saltos", "Sprünge", "Ugrások" },
            new[] { "Ducks", "Aplecări", "Esquives", "Schivate", "Agachadas", "Abaixamentos", "Ducker", "Lehajlások" },
            new[] { "Metres", "Metri", "Mètres", "Metri", "Metros", "Metros", "Meter", "Méter" },
            new[] { "Magnet", "Magnet", "Aimant", "Magnete", "Imán", "Íman", "Magnet", "Mágnes" },
            new[] { "Shield", "Scut", "Bouclier", "Scudo", "Escudo", "Escudo", "Schild", "Pajzs" },
            new[] { "Rank", "Rang", "Rang", "Grado", "Rango", "Nível", "Rang", "Rang" },
            new[] { "Best", "Record", "Record", "Record", "Récord", "Recorde", "Rekord", "Rekord" },
            new[] { "C: outfit", "C: ținuta", "C : tenue", "C: tenuta", "C: traje", "C: traje", "C: Outfit", "C: öltözet" },
            // 40
            new[] { "Arrows/WASD · Space turbo · P pause", "Săgeți/WASD · Spațiu turbo · P pauză", "Flèches/WASD · Espace turbo · P pause", "Frecce/WASD · Spazio turbo · P pausa", "Flechas/WASD · Espacio turbo · P pausa", "Setas/WASD · Espaço turbo · P pausa", "Pfeile/WASD · Leertaste Turbo · P Pause", "Nyilak/WASD · Szóköz turbó · P szünet" },
            new[] { "Hold ← → to wind up, let go to hop", "Ține ← → apăsat, eliberează ca să sari", "Maintiens ← →, relâche pour sauter", "Tieni ← →, rilascia per saltare", "Mantén ← →, suelta para saltar", "Segura ← →, solta para saltar", "← → halten, loslassen zum Springen", "Tartsd ← →, engedd el az ugráshoz" },
            new[] { "Swallow what is smaller than you", "Înghite ce e mai mic decât tine", "Avale plus petit que toi", "Ingoia chi è più piccolo", "Traga lo más pequeño que tú", "Engole o que é menor que tu", "Schluck, was kleiner ist", "Nyeld el a nálad kisebbet" },
        };

        public static string T(int i) => Table[i][Lang];
    }
}
