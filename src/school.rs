//! Driving school: four lessons, each on a fixed showcase stage, graded from a recorded run.
//! A lesson is passed by *how* you drove, not only by finishing: the grade is computed by
//! replaying the run, so it cannot be argued with. The tips come in the eight interface languages.
use crate::game::Game;
use crate::i18n::Lang;
use crate::run::{input, Run};

pub struct Lesson {
    /// showcase stage the lesson is driven on (1-based)
    pub stage: usize,
    pub id: &'static str,
}

pub const LESSONS: [Lesson; 4] = [
    Lesson {
        stage: 1,
        id: "road",
    },
    Lesson {
        stage: 2,
        id: "hands",
    },
    Lesson {
        stage: 3,
        id: "clean",
    },
    Lesson {
        stage: 4,
        id: "margin",
    },
];

/// (title, what is measured and how to improve) for every lesson, per language.
const TEXT: [[(&str, &str); 4]; 8] = [
    [
        ("Stay on the road", "Finish with at most 3 % of the time off the tarmac. Look at the next bend, not at the car."),
        ("Gentle hands", "Finish with at most 45 steering reversals a minute. Small, early inputs beat sawing at the wheel."),
        ("Clean driving", "Finish with at most 3 hard impacts. Lift off before a bend and pick a gap before you overtake."),
        ("Time in hand", "Finish with at least 10 seconds left on the clock. Smooth is fast: every correction costs speed."),
    ],
    [
        ("Rămâi pe șosea", "Termină cu cel mult 3 % din timp pe lângă asfalt. Privește următoarea curbă, nu mașina."),
        ("Mâini ușoare", "Termină cu cel mult 45 de inversări de volan pe minut. Mișcări mici și timpurii, nu zbateri."),
        ("Condus curat", "Termină cu cel mult 3 lovituri puternice. Ridică piciorul înainte de curbă și alege un gol înainte de depășire."),
        ("Timp în plus", "Termină cu cel puțin 10 secunde rămase. Fluiditatea e viteză: fiecare corecție costă."),
    ],
    [
        ("Rester sur la route", "Terminez avec au plus 3 % du temps hors de l'asphalte. Regardez le prochain virage, pas la voiture."),
        ("Mains douces", "Terminez avec au plus 45 inversions de volant par minute. De petits gestes précoces, pas de sciage."),
        ("Conduite propre", "Terminez avec au plus 3 chocs violents. Levez le pied avant le virage et choisissez un espace avant de dépasser."),
        ("Du temps en réserve", "Terminez avec au moins 10 secondes restantes. La douceur est rapide : chaque correction coûte de la vitesse."),
    ],
    [
        ("Restare sulla strada", "Finisci con al massimo il 3 % del tempo fuori dall'asfalto. Guarda la curva successiva, non l'auto."),
        ("Mani gentili", "Finisci con al massimo 45 inversioni di sterzo al minuto. Piccoli gesti in anticipo, non colpi di volante."),
        ("Guida pulita", "Finisci con al massimo 3 urti forti. Alza il piede prima della curva e scegli uno spazio prima di sorpassare."),
        ("Tempo di scorta", "Finisci con almeno 10 secondi rimasti. La fluidità è velocità: ogni correzione costa."),
    ],
    [
        ("Seguir en la carretera", "Termina con como máximo el 3 % del tiempo fuera del asfalto. Mira la siguiente curva, no el coche."),
        ("Manos suaves", "Termina con como máximo 45 inversiones de volante por minuto. Gestos pequeños y tempranos, no sierra."),
        ("Conducción limpia", "Termina con como máximo 3 impactos fuertes. Levanta antes de la curva y elige un hueco antes de adelantar."),
        ("Tiempo de sobra", "Termina con al menos 10 segundos restantes. La suavidad es velocidad: cada corrección cuesta."),
    ],
    [
        ("Ficar na estrada", "Termine com no máximo 3 % do tempo fora do asfalto. Olhe para a curva seguinte, não para o carro."),
        ("Mãos suaves", "Termine com no máximo 45 inversões de volante por minuto. Gestos pequenos e cedo, não serrar."),
        ("Condução limpa", "Termine com no máximo 3 impactos fortes. Levante antes da curva e escolha um espaço antes de ultrapassar."),
        ("Tempo de sobra", "Termine com pelo menos 10 segundos restantes. A suavidade é velocidade: cada correção custa."),
    ],
    [
        ("Auf der Straße bleiben", "Beende mit höchstens 3 % der Zeit neben dem Asphalt. Schau auf die nächste Kurve, nicht aufs Auto."),
        ("Sanfte Hände", "Beende mit höchstens 45 Lenkrichtungswechseln pro Minute. Kleine, frühe Bewegungen statt Sägen."),
        ("Sauber fahren", "Beende mit höchstens 3 harten Stößen. Geh vor der Kurve vom Gas und such dir eine Lücke vor dem Überholen."),
        ("Zeit übrig", "Beende mit mindestens 10 Sekunden Restzeit. Ruhe ist schnell: jede Korrektur kostet Tempo."),
    ],
    [
        ("Maradj az úton", "Az idő legfeljebb 3 %-ában legyél az aszfalton kívül. A következő kanyart nézd, ne az autót."),
        ("Finom kéz", "Percenként legfeljebb 45 kormányirány-váltással érj célba. Kicsi, korai mozdulatok, ne fűrészelj."),
        ("Tiszta vezetés", "Legfeljebb 3 kemény ütközéssel érj célba. Kanyar előtt engedd el a gázt, előzés előtt válassz rést."),
        ("Időtartalék", "Legalább 10 másodperc maradjon az órán. A simaság gyors: minden korrekció sebességbe kerül."),
    ],
];

pub fn title(l: Lang, i: usize) -> &'static str {
    TEXT[l as usize][i.min(3)].0
}

pub fn tip(l: Lang, i: usize) -> &'static str {
    TEXT[l as usize][i.min(3)].1
}

/// What a graded run showed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grade {
    pub finished: bool,
    pub pass: bool,
    /// the measured value (percent off-road, reversals a minute, hard impacts, seconds left)
    pub value: f32,
}

/// Grade `run` for lesson `i` (0-based). The run must be on the lesson's stage.
pub fn grade(i: usize, run: &Run) -> Option<Grade> {
    let lesson = LESSONS.get(i)?;
    if run.stage.encode() != crate::showcase::stage(lesson.stage)?.encode() {
        return None;
    }
    let mut off = 0usize;
    let mut flips = 0usize;
    let mut last_dir = 0i8;
    let mut hits = 0usize;
    let mut prev_speed = 0.0f32;
    let mut left = 0.0f32;
    let mut total = 0usize;
    let o = run.replay_with(|g: &Game, n| {
        total = n;
        if g.x.abs() > 1.0 {
            off += 1;
        }
        let b = input(run.steps[n - 1]);
        let dir = b.right as i8 - b.left as i8;
        if dir != 0 {
            if last_dir != 0 && dir != last_dir {
                flips += 1;
            }
            last_dir = dir;
        }
        if prev_speed > 2000.0 && g.speed < prev_speed * 0.7 && !b.brake {
            hits += 1;
        }
        prev_speed = g.speed;
        left = g.time;
    });
    let mins = (total as f32 * crate::run::DT / 60.0).max(0.1);
    let (value, ok) = match lesson.id {
        "road" => {
            let v = 100.0 * off as f32 / total.max(1) as f32;
            (v, v <= 3.0)
        }
        "hands" => {
            let v = flips as f32 / mins;
            (v, v <= 45.0)
        }
        "clean" => (hits as f32, hits <= 3),
        _ => (left, left >= 10.0),
    };
    Some(Grade {
        finished: o.finished,
        pass: o.finished && ok,
        value,
    })
}
