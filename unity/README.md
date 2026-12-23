# TurboCursa 3D (Unity)

Versiuni 3D ale jocurilor TurboCursa și Faleza, plus jocuri originale. Totul este construit din cod,
fără modele, imagini sau sunete importate. Pipeline Built-in, cu shadere proprii.

## Pornire
1. Unity Hub > Add project from disk (Unity 2022.3 LTS sau Unity 6).
2. File > New Scene (goală), apoi Play. Jocul pornește singur.
3. Executabil: meniul TurboCursa > Build Linux / Windows / WebGL / Android (cu modulul platformei instalat).

## Jocuri
- 13 pe drum: Campanie, Contracronometru, Fără sfârșit, Ora de vârf, Colecționar, Slalom, Oglindă,
  Pană de curent, Zen, Versus, Etapa zilei, Urmărire (5 loviri opresc hoțul), Până la răsărit (ai grijă la benzină).
- Faleza (misiuni, ranguri, ținute, top 5) și Duel Faleza.
- Arena vârtejurilor (1 sau 2 jucători) și Evadare pe acoperișuri (contra botului sau în 2).

## Comenzi
| Ce | Taste |
| --- | --- |
| Meniu | ↑ ↓ și Enter sau clic; L limba; M sunet; C ținuta din Faleza |
| Un jucător | săgeți sau WASD, Spațiu = turbo |
| Doi jucători | jucătorul 1: WASD, jucătorul 2: săgeți ; în Versus turbo: Q, respectiv Spațiu |
| Evadare | ții stânga/dreapta ca să încarci saltul, eliberezi ca să sari |
| Oriunde | P pauză, Esc meniu |
| Tactil | butoane pe ecran pentru jucătorul 1 |

## Verificat și neverificat
- `cd Tests && dotnet run`: regulile tuturor jocurilor și tabela de texte.
- Scripturile de joc compilează cu bibliotecile de referință UnityEngine 2021.3.
- NU a fost deschis în Unity Editor: shaderele, `Assets/Editor`, aspectul, sunetul și controlul tactil nu sunt testate.
- Nu sunt portate din varianta Rust: cariera, campionatul, garajul, raliul, insignele, școala, editorul de trasee, gamepad-ul.
