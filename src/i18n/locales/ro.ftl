# Română — traducere completă întreținută de mentenarii proiectului.

app-name = animaEngine

settings-tab-inspector = Inspector
settings-tab-scene = Scenă
settings-tab-appearance = Aspect
entity-count-zero = Niciun personaj
entity-count-singular = { $n } personaj
entity-count-plural = { $n ->
        [few] { $n } personaje
       *[other] { $n } de personaje
    }

inspector-section-position = Poziție
inspector-section-appearance = Aspect
inspector-section-animation = Animație
animation-easing-label = Easing
easing-linear = Linear
easing-ease-in-quad = Ease in
easing-ease-out-quad = Ease out
easing-ease-in-out-quad = Ease in / out
easing-sine = Sinus
easing-bounce-out = Bounce out
inspector-section-behavior = Comportament
inspector-section-talk = Spune
inspector-talk-hint = O replică pe rând. O atingere pe personaj în modul de editare îl face să spună una și poate vorbi și singur.
inspector-talk-placeholder = Salut!
inspector-talk-pace = Vorbește
inspector-talk-only-poked = Doar când e atins
inspector-talk-every = Cam la fiecare { $minutes } min
inspector-talk-say-now = Spune una acum
placeholders-hint = Într-o replică, { $time }, { $day }, { $date } și { $name } se completează când e spusă.
placeholder-date = { $day } { $month }
weekday-0 = duminică
weekday-1 = luni
weekday-2 = marți
weekday-3 = miercuri
weekday-4 = joi
weekday-5 = vineri
weekday-6 = sâmbătă
month-1 = ianuarie
month-2 = februarie
month-3 = martie
month-4 = aprilie
month-5 = mai
month-6 = iunie
month-7 = iulie
month-8 = august
month-9 = septembrie
month-10 = octombrie
month-11 = noiembrie
month-12 = decembrie
inspector-sound-label = Sunet la atingere
inspector-sound-none = Niciunul
inspector-sound-play = Redă
inspector-sound-hint = Fișierele de sunet (.ogg, .wav, .flac, .mp3) puse în { $path } apar aici.
inspector-bubble-colour = Culoarea balonului
inspector-bubble-size = Mărimea textului
inspector-bubble-reset = Implicit
inspector-hours-label = Doar la anumite ore
inspector-hours-hint = În afara acestor ore nu apare pe ecran — fantoma noaptea, soarele ziua. În modul de editare apar toți, ca să poată fi editați.
inspector-hours-from = de la
inspector-hours-to = până la
inspector-visible = Vizibil
inspector-gravity = Gravitație
inspector-scale = Scară
inspector-behavior-speed = Viteză
inspector-follow-target = Urmează
inspector-follow-distance = Distanță
inspector-follow-nobody = (nimeni)
inspector-follow-none-free = Nu are pe cine urma: celelalte lipsesc sau îl urmează deja pe acesta.
inspector-tag-partner = Se joacă cu
inspector-tag-hint = Se fugăresc o vreme — cine e „el” aleargă după celălalt — apoi se odihnesc un minut și jumătate. Celălalt nu are nevoie de nicio setare.
inspector-behavior-comfort = Distanță de confort
inspector-behavior-amplitude = Amplitudine
inspector-behavior-period = Perioadă
inspector-double-click-reset-hint = Dublu-click pentru a reveni la valoarea implicită.
inspector-opacity = Opacitate
inspector-fps = FPS
inspector-playing = Redă
inspector-x = X
inspector-y = Y
inspector-z-index = z-index
inspector-nothing-selected-headline = Nimic selectat
inspector-nothing-selected-hint = Apasă pe un personaj din tab-ul Scenă, sau apasă N pentru a parcurge personajele.

behavior-idle = Pe loc
behavior-walk = Plimbare
behavior-follow = Urmărește cursorul
behavior-follow-edit-mode-only = Desktopul acesta îi spune aplicației unde e cursorul doar în modul editare: în afara lui, personajul merge unde a fost cursorul ultima oară.
behavior-follow-character = Urmează un personaj
behavior-play-tag = Joacă de-a prinselea
behavior-wander = Rătăcire delimitată
behavior-bounce = Săritură
behavior-bounce-axis = Axă
behavior-bounce-horizontal = Orizontală
behavior-bounce-vertical = Verticală
behavior-bounce-both = Ambele (cerc)
behavior-script = Script
behavior-script-path-label = Cale
behavior-script-path-hint = Relativă la biblioteca ta de resurse — { $path }
behavior-script-params = Parametri
behavior-script-param-name = nume
behavior-script-add-param = Adaugă
behavior-script-remove-param = Elimină acest parametru
script-failed-toast = Scriptul de comportament { $script } a eșuat: { $error }
sound-failed-toast = Sunetul { $sound } nu a putut fi redat: { $error }

scene-empty-headline = Scenă goală
scene-empty-hint = Trage un fișier PNG / GIF / WebP / MP4 peste suprapunere — sau încearcă un preset mai jos.
scene-drop-hint = Trage un fișier PNG / GIF / WebP peste suprapunere pentru a adăuga un personaj.
scene-character-hidden = { $name } (ascuns)
# "Add file…" (1.4): machine-translated, pending native review.
scene-add-file = Adaugă fișier…
scene-add-file-tooltip = Alege imagini sau clipuri de adăugat ca personaje.
scene-paste = Lipește
scene-paste-tooltip = Adaugă personajele copiate în această scenă. Copiate: { $count }
scene-paste-empty = Lipește o imagine sau fișiere copiate din altă parte — ori personaje: selectează-le și apasă Ctrl+C sau dă click dreapta pe ele și alege Copiază, în scena asta sau în alta.
file-chooser-title = Adaugă personaje
file-chooser-filter = Imagini și clipuri
share-chooser-title = Partajează o scenă
gif-chooser-title = Salvează un GIF
character-chooser-title = Partajează un personaj
backup-chooser-title = Copie de rezervă animaEngine
restore-chooser-title = Restaurează o copie de rezervă
restore-chooser-filter = Copii de rezervă animaEngine
import-chooser-title = Importă o scenă
import-chooser-filter = Scene și personaje animaEngine
file-chooser-unavailable-toast = Selectorul de fișiere nu s-a putut deschide. Are nevoie de xdg-desktop-portal.
scene-presets-header = Preseturi
scene-groups-header = Grupuri
scene-characters-header = Personaje
scene-together-header = Împreună
scene-preset-append = Adaugă
scene-preset-replace = Înlocuiește
scene-preset-replace-tooltip = Șterge scena curentă înainte să adauge

monitor-section-header = Monitoare
monitor-mode-label = Distribuție
monitor-mode-per-monitor = Pe fiecare monitor
monitor-mode-span = Întinde pe toate monitoarele
monitor-mode-span-unsupported = Pe acest backend o suprapunere nu poate acoperi mai multe monitoare — folosește „per monitor”.
monitor-mode-single = Un singur monitor
scene-window-awareness = Aterizează pe ferestre (X11)
scene-window-awareness-tooltip = Personajele cu fizică activă aterizează și merg pe marginea de sus a ferestrelor deschise. Doar pe sesiuni X11 — Wayland nu expune pozițiile ferestrelor, deci acolo nu are efect.
scene-window-awareness-unavailable = Indisponibil pe Wayland nativ — niciun protocol nu expune pozițiile ferestrelor.
monitor-pin-label = Pinează pe monitor
monitor-pin-auto = Auto (urmează poziția)
monitor-pinned-toast = Personaj fixat pe { $name }
monitor-pin-cleared-toast = Personajul urmează acum poziția
monitor-no-monitors-detected = Niciun monitor detectat

appearance-theme-header = Temă
appearance-theme-label = Temă
appearance-language-header = Limbă
appearance-language-no-font = Nu există niciun font instalat pentru acest scris — instalează întâi un pachet Noto CJK.
theme-dark = Întunecat
theme-light = Luminos
theme-dark-hc = Întunecat · Contrast ridicat
theme-light-hc = Luminos · Contrast ridicat

onboarding-tabs = Setările stau în cinci taburi — Inspector, Scenă, Bibliotecă, Aspect, Scurtături.
onboarding-quick-toggles = Sfat: V comută vizibilitatea, G comută gravitația — fără să deschizi acest panou.
onboarding-theme = Temele se aplică instant — niciun restart necesar.
onboarding-coach-step1 = Bun venit! Personajele trăiesc pe desktop. Apasă butonul cu rotiță din colțul din dreapta-sus ca să intri în modul de editare.
onboarding-coach-step1-hidden-button = Bun venit! Personajele trăiesc pe desktop. Apasă { $edit } ca să intri în modul de editare, sau folosește tray-ul ori pornește animaEngine încă o dată din aplicații.
onboarding-coach-step2 = Trage un PNG, GIF, WebP sau MP4 oriunde pe ecran ca să-l adaugi ca personaj. Panoul lateral editează tot ce selectezi.
onboarding-coach-step3 = { $palette } deschide paleta de comenzi. { $edit } comută modul de editare de oriunde, { $hide } ascunde suprapunerea.
onboarding-coach-next = Înainte
onboarding-coach-skip = Sari peste tur
onboarding-coach-done = Am înțeles
first-run-title = Bun venit în animaEngine
first-run-intro = Alege cine locuiește pe desktopul tău. Poți schimba toate acestea mai târziu, din setări.
first-run-characters = Personaje
first-run-characters-hint = Clic pe unul ca să-l pui pe desktop sau ca să-l scoți de acolo.
first-run-preset = Sau pornește de la o scenă
first-run-preset-pick = Alege o scenă
first-run-continue = Continuă
palette-replace-row = Înlocuiește scena cu: { $preset }
palette-append-row = Adaugă preset-ul: { $preset }
palette-footer-hint = Esc închide · Ctrl+K comută · ↑↓ + Enter alege
onboarding-dismiss = Închide

menu-duplicate = Duplică
menu-copy = Copiază
menu-save-gif = Salvează ca GIF…
menu-share-character = Partajează personajul…
menu-cut = Decupează
menu-reset-transform = Resetează transformul
menu-toggle-gravity = Comută gravitația
menu-bring-forward = Adu în față
menu-send-backward = Trimite în spate
menu-delete = Șterge

toggle-enter-edit = Intră în mod editare
toggle-exit-edit = Ieși din mod editare

# Palette placeholder (1.4): machine-translated, pending native review.
palette-search-placeholder = Scrie pentru a căuta acțiuni, teme și preseturi…
palette-switch-theme = Schimbă pe tema { $theme }

settings-tab-library = Bibliotecă

# Asset library tab
library-empty-headline = Niciun asset indexat
library-empty-hint = Trage fișiere în { $path } sau setează ANIMA_ASSETS_DIR.
library-no-asset-root = Niciun director de assets găsit. Creează unul la { $path }
library-search-placeholder = Caută assets…
library-no-match = Nimic nu se potrivește căutării
library-add-to-scene = Adaugă în scenă
library-builtin-header = Personaje incluse
library-builtin-hint = Desenate de aplicație. Clic pe unul ca să-l adaugi în scenă.
library-kind-image = Imagine
library-kind-animated = Animat
library-kind-video = Video
library-asset-added-toast = { $name } adăugat în scenă
library-count = { $n ->
        [one] { $n } asset indexat
        [few] { $n } assets indexate
       *[other] { $n } de assets indexate
    }

# ── Tab Scurtături (D.1) ───────────────────────────────────────────
settings-tab-keybindings = Scurtături
keybindings-unbound = (nelegat)
keybindings-add = Adaugă
keybindings-recording = Apasă o combinație… (Esc pentru anulare)
keybindings-conflict = Conflict cu { $action }
keybindings-reset-all = Resetează tot la implicit
keybindings-reset-one = Resetează la implicit
keybindings-remove-chord = Elimină această combinație
keybindings-help = Scurtăturile personalizate se salvează în config.toml
# Modifier names as this language's keyboards print them. Display only:
# config.toml always stores the English names. Kept in English unless
# the convention is certain; see R39 in docs/runtime-findings.md.
key-mod-ctrl = Ctrl
key-mod-shift = Shift
key-mod-alt = Alt
key-mod-super = Super
key-escape = Esc
key-space = Spațiu
key-tab = Tab
key-enter = Enter
key-backspace = Backspace
key-delete = Del
key-home = Home
key-end = End
key-page-up = PgUp
key-page-down = PgDn

# ── Etichete acțiuni (D.1.7) ──────────────────────────────────────────
action-toggle-edit-mode = Comută modul editare
action-hide-overlay = Ascunde / arată suprapunerea
action-pause-all = Oprește toate animațiile
action-toggle-focus = Pornește sau oprește cronometrul de concentrare
action-toggle-snooze = Ațipește 15 minute sau trezește-te
action-toggle-mute = Dezactivează sau activează sunetele
action-quit-with-save = Ieșire (salvează configurația)
action-save-now = Salvează configurația acum
action-open-command-palette = Paleta de comenzi
# Undo (1.5): machine-translated, pending native review.
action-undo = Anulează
action-redo = Refă

# Groups (1.5): machine-translated, pending native review.
action-group-selected = Grupează selecția
action-ungroup-selected = Desface grupurile selecției
menu-group = Grupează
menu-ungroup = Desface grupul
group-default-name = Grupul { $number }
group-copy-name = { $name } (copie)
toast-grouped = Grupate ca { $name }
toast-ungrouped = Grupuri desfăcute: { $count }
toast-nothing-to-ungroup = Nimic din selecție nu e într-un grup
scene-groups-empty-hint = Selectează mai multe personaje și apasă Ctrl+G — sau dă click dreapta pe ele și alege Grupează.
scene-group-members = Personaje: { $count }
scene-group-select-tooltip = Selectează personajele din acest grup
scene-group-rename = Redenumește grupul
scene-group-show = Arată grupul
scene-group-hide = Ascunde grupul
scene-group-ungroup = Desface grupul — personajele rămân

# Arrange and snap (1.5): machine-translated, pending native review.
arrange-align-left = Aliniază marginile din stânga
arrange-align-center = Centrează pe o linie verticală
arrange-align-right = Aliniază marginile din dreapta
arrange-align-top = Aliniază marginile de sus
arrange-align-middle = Centrează pe o linie orizontală
arrange-align-bottom = Aliniază marginile de jos
arrange-distribute-horizontally = Distribuie egal pe orizontală
arrange-distribute-vertically = Distribuie egal pe verticală
scene-snap = Lipește la tragere
scene-snap-tooltip = Marginile și centrele se lipesc de ale ecranelor și ale altor personaje. Ține Alt apăsat în timpul tragerii ca să le plasezi liber.
scene-bump = Personajele se ciocnesc între ele
scene-bump-tooltip = Cu gravitația pornită (G), personajele aterizează pe capul altora; cele care merg se întorc când se întâlnesc.
scene-greet = Personajele se salută când se întâlnesc
scene-greet-tooltip = Doi care ajung unul lângă altul — mergând, urmărindu-se, aterizând unul pe altul — se opresc o clipă și se salută, cu o inimioară. Nu prea des.
greet-hi = Salut!
greet-hello = Bună!
greet-hey = Hei!

action-cycle-entity = Treci la următorul personaj
action-select-all = Selectează toate personajele
action-open-context-menu = Deschide meniul selecției
action-delete-selected = Șterge personajul selectat
action-nudge-up = Mută selecția în sus
action-nudge-down = Mută selecția în jos
action-nudge-left = Mută selecția la stânga
action-nudge-right = Mută selecția la dreapta
action-center-on-screen = Centrează selecția pe ecran
action-toggle-visible = Comută vizibilitatea
action-toggle-gravity = Comută gravitația
action-toggle-playback = Comută redare / pauză
action-duplicate-selected = Duplică selecția
action-copy-selected = Copiază selecția
action-cut-selected = Decupează selecția
action-paste = Lipește
action-reset-transform = Resetează scară / opacitate
action-bring-forward = Adu selecția în față
action-send-backward = Trimite selecția în spate
action-fps-up = Crește FPS-ul
action-fps-down = Scade FPS-ul
action-opacity-up = Crește opacitatea
action-opacity-down = Scade opacitatea
action-cycle-monitor = Schimbă monitorul personajului
action-show-entity-info = Arată detaliile personajului
action-show-help = Arată ajutor pentru taste

# ── Secțiune accesibilitate în tab-ul Aspect (D.3) ────────────────────
appearance-accessibility-header = Accesibilitate
appearance-accesskit-label = Suport pentru cititoare de ecran
# Screen readers (1.4): machine-translated, pending native review.
appearance-accesskit-hint = Permite cititoarelor de ecran (Orca și altele, prin AT-SPI) să citească și să folosească panourile. Dezactivat, un cititor de ecran vede o fereastră goală. Notă: cât timp rulează unul, textul tastat în panouri ajunge pe magistrala AT-SPI, unde îl poate citi orice proces care rulează ca utilizatorul tău.
# Machine-translated, pending native review.
appearance-accesskit-unsupported = Cititoarele de ecran nu sunt încă suportate pe acest sistem.
appearance-reduced-motion-label = Redu mișcarea
appearance-reduced-motion-hint = Sare peste tranzițiile UI (glisarea panoului, fade-uri, pop-ul paletei) și oprește săltatul decorativ. Animațiile care transmit stare rulează în continuare.
appearance-reduced-motion-desktop = Se aplică pentru că desktopul tău cere mai puțină mișcare.
appearance-large-bubbles-label = Text mare în baloane
appearance-large-bubbles-hint = Textul din toate baloanele e mai mare, ca să se citească de la distanță sau cu vedere slabă.
appearance-hover-startle-label = Tresărire la hover
appearance-hover-startle-hint = Mascotele se feresc de cursor când se apropie de ele. Urmărirea cursorului e doar pe X11, deci pe Wayland nativ reacționează doar în modul editare.
# Full-screen apps (1.5): machine-translated, pending native review.
appearance-fullscreen-label = Când o aplicație e pe tot ecranul
appearance-fullscreen-hint = Jocuri, videoclipuri și prezentări care umplu ecranul. Merge pe X11 și pe compozitoarele Wayland precum sway și Hyprland; pe GNOME și KDE cu Wayland, doar pentru aplicațiile care rulează prin XWayland.
appearance-apps-label = Ascunde și pentru aceste aplicații
appearance-apps-hint = Cât timp una dintre ele e fereastra din față — un apel video, un stream, un joc — personajele se ascund, ca pentru o aplicație pe tot ecranul. X11 și compozitoare Wayland precum sway și Hyprland; sub GNOME și KDE pe Wayland, doar aplicațiile care rulează prin XWayland.
appearance-apps-remove = Elimină { $app }
appearance-apps-add = Adaugă o aplicație deschisă…
appearance-apps-none-open = Nu e deschisă nicio aplicație pe care sesiunea asta o poate vedea.
appearance-behind-windows-label = În spatele ferestrelor
appearance-behind-windows-hint = Personajele stau pe desktop, sub ferestre, în loc să stea peste ele. Modul de editare le aduce în față; dacă butonul ⚙ e acoperit, îl deschizi cu { $edit } sau din tray.
appearance-tap-label = Personajele pot fi atinse
appearance-tap-hint = Și în afara modului de editare: o atingere pe un personaj îl împunge — un salt și o replică a lui. Clickurile din rest ajung în continuare la ferestre, iar aplicația în care scrii păstrează tastatura.
appearance-toggle-button-label = Arată butonul ⚙
appearance-toggle-button-hint = Butonul din colțul din dreapta-sus care deschide modul de editare. Ascuns, nu mai prinde clicuri: deschizi modul de editare cu { $edit }, din tray sau pornind animaEngine încă o dată din aplicații.
appearance-effects-label = Mici efecte
appearance-effects-hint = Inimioare când atingi un personaj, un nor de praf unde unul aterizează cu putere și z-uri când adorm. Niciunul cu Redu mișcarea.
appearance-bedtime-label = Ora de culcare
appearance-bedtime-hint = Personajele ațipesc între aceste ore, oricine ar fi la tastatură; modul de editare le trezește cât durează. Noaptea contează ca pauză pentru remindere.
appearance-moods-label = Dispoziție după ora din zi
appearance-moods-hint = Mai vioi dimineața, mai lenți seara — mersul și animația urmează ceasul — iar, cu ora de culcare pornită, un căscat în jumătatea de oră dinainte.
appearance-sounds-mute = Dezactivează sunetele
appearance-sounds-hint = Atingeri, mementouri, cronometrul de concentrare și scripturi. Cu sunetele dezactivate nu se aude nimic, iar dispozitivul audio rămâne închis.
appearance-sounds-volume = Volum
appearance-sounds-bedtime = Liniște la ora de culcare
appearance-sounds-bedtime-hint = Niciun sunet cât timp personajele dorm la ora de culcare.
mood-yawn = *cască*
appearance-bedtime-from = de la
appearance-bedtime-to = până la
fullscreen-hide = Ascunde personajele
fullscreen-pause = Pune-le pe pauză
fullscreen-ignore = Lasă-le să meargă
# Pausing when away (1.5): machine-translated, pending native review.
appearance-away-label = Pauză când nu sunt la calculator
appearance-away-hint = Fără mouse sau tastatură atâta timp, personajele se opresc, aterizează și ațipesc; următoarea ta acțiune le trezește.
away-never = Niciodată
away-after-minutes = După { $minutes } min
appearance-away-unavailable = Sesiunea asta nu poate ști când nu ești la calculator: e nevoie de GNOME, un server X adevărat sau un compositor Wayland cu notificări de inactivitate.
appearance-battery-label = Pauză pe baterie
appearance-battery-hint = Personajele stau pe loc cât timp calculatorul merge pe baterie.
appearance-frame-rate-label = Cadre pe secundă cât se mișcă
appearance-frame-rate-hint = Un personaj care merge, sare sau urmărește pe altul redesenează toată suprapunerea la fiecare cadru. La 30 pe secundă placa grafică are jumătate din muncă, iar personajele merg la fel de repede. În modul de editare se desenează mereu 60.
frame-rate-smooth = 60, cel mai fluid
frame-rate-light = 30, mai ușor
frame-rate-light-on-battery = 30 pe baterie, altfel 60
appearance-welcome-label = Salută-mă când revin
appearance-welcome-hint = După o vreme departe de calculator, un personaj te salută când revii — „Bună dimineața!” după noapte. Nu la ora de culcare.
appearance-backup = Fă o copie de rezervă…
appearance-backup-hint = Totul într-un singur fișier — setări, scene salvate, imaginile lor — de păstrat sau de mutat pe alt calculator.
appearance-restore = Restaurează…
appearance-restore-hint = Adu înapoi o copie de rezervă: scenele ei se adaugă lângă ale tale, iar setările ei le înlocuiesc pe acestea (cele vechi rămân în config.toml.before-restore).
welcome-back = Bine ai revenit!
welcome-morning = Bună dimineața!
# Start at login (1.5): machine-translated, pending native review.
appearance-autostart-label = Pornește la autentificare
appearance-autostart-hint = Pornește animaEngine când intri în sesiunea desktop.
appearance-autostart-reason = Ca să pornească animaEngine când intri în sesiune.
appearance-autostart-failed = Nu s-a putut schimba: { $error }
# Named scenes (1.5): machine-translated, pending native review.
scene-scenes-header = Scene
scene-scenes-hint = Salvează ce e pe ecran sub un nume și revino la el aici, din paleta de comenzi sau cu „Scena următoare” din tray.
scene-scene-name-hint = Numele scenei
scene-scene-save-new = Salvează ca scenă
scene-scene-load-tooltip = Treci la scena asta — Anulează te întoarce
scene-scene-save-over = Salvează ce e pe ecran ca { $name }
scene-scene-share = Partajează { $name } ca un singur fișier, cu tot cu imagini
scene-import = Importă…
scene-import-tooltip = Deschide o scenă pe care ți-a trimis-o cineva (un fișier .animascene). Merge și să tragi fișierul pe suprapunere.
scene-scene-delete = Șterge scena
scene-scene-delete-confirm = Ștergi?
scene-scene-delete-cancel = Păstreaz-o
scene-scene-save-failed = Nesalvată: { $error }
scene-scene-delete-failed = Neștearsă: { $error }
toast-scene-loaded = Scenă: { $name }
toast-scene-partly-read = Unele personaje din ea nu au putut fi citite — de la o versiune mai nouă sau cu greșeli de scriere — și au fost lăsate deoparte.
toast-scene-failed = Scena nu s-a încărcat: { $error }
toast-scene-shared = Scenă gata de partajat: { $path }
toast-scene-shared-scripts = Scripturile de comportament nu se partajează; personaje care stau pe loc în fișier: { $count }
toast-scene-share-failed = Partajarea a eșuat: { $error }
toast-gif-saved = GIF salvat: { $path }
toast-gif-failed = GIF-ul nu a putut fi salvat: { $error }
toast-character-shared = Personaj gata de partajat: { $path }
toast-character-shared-script = Scriptul de comportament nu se partajează: în fișier personajul stă pe loc.
toast-character-added = Adăugat { $name }
toast-characters-added = Personaje adăugate: { $count }
toast-backup-saved = Copie de rezervă salvată: { $path }
toast-backup-failed = Copia de rezervă sau restaurarea a eșuat: { $error }
toast-restored = Restaurat: setările, și scene adăugate: { $count }
toast-scene-imported = Scenă importată: { $name }
toast-scene-import-failed = Importul a eșuat: { $error }
toast-no-scenes = Încă nu ai scene salvate — salvează una în tabul Scenă.
palette-load-scene = Treci la scena: { $name }
palette-snooze-minutes = { $minutes ->
        [one] Ațipește { $minutes } minut
        [few] Ațipește { $minutes } minute
       *[other] Ațipește { $minutes } de minute
    }
palette-focus-start = Pornește cronometrul de concentrare
palette-focus-stop = Oprește cronometrul de concentrare
palette-snooze-morning = Ațipește până dimineață
tray-next-scene = Scena următoare
tray-show-overlay = Arată suprapunerea
tray-hide-overlay = Ascunde suprapunerea
tray-snoozing-until = Ațipire până la { $until }
tray-wake = Trezește-te acum
tray-quit = Ieșire
palette-mute = Dezactivează sunetele
palette-unmute = Activează sunetele
# Reminders (1.5): machine-translated, pending native review.
scene-reminders-header = Mementouri
scene-reminders-hint = Un personaj îl spune din când în când, într-un balon. Timpul petrecut departe de calculator contează ca pauză și o ia de la capăt.
scene-focus-header = Cronometru de concentrare
scene-focus-hint = Lucrezi o vreme, apoi un personaj îți spune că e timpul pentru o pauză — și când să revii. Între timp, mementourile așteaptă. Și din paleta de comenzi sau cu „Pornește cronometrul de concentrare” din tray.
scene-focus-work = Lucru
scene-focus-break = Pauză
scene-focus-start = Pornește
scene-focus-stop = Oprește
scene-focus-working = Concentrare până la { $until }
scene-focus-on-break = În pauză până la { $until }
reminder-sound-label = Sunet la mementouri și la cronometrul de concentrare
reminder-sound-none = Niciunul
reminder-sound-speaker = Sunetul de atingere al vorbitorului
reminder-notify-label = Și ca notificări pe desktop
reminder-notify-hint = Mementourile și cronometrul de concentrare apar și în notificările desktopului — imediat, când personajele nu se văd, în loc să le aștepte.
focus-said-started = E timpul să te concentrezi — până la { $until }.
focus-said-break = Pauză! Revenim la { $until }.
focus-said-back = Pauza s-a terminat — înapoi la treabă până la { $until }.
scene-reminder-every = la fiecare { $minutes } min
scene-reminder-anyone = orice personaj
scene-reminder-delete = Șterge mementoul
scene-reminder-text-hint = Ce să spună
scene-reminder-minutes = La fiecare (minute)
scene-reminder-timed = La o oră anume
scene-reminder-at = la
scene-reminder-on-date = la o dată
scene-reminder-days = Zile
scene-reminder-date = Data
scene-reminder-who = Cine îl spune
scene-reminder-add = Adaugă memento
reminder-break = E timpul pentru o pauză scurtă!
reminder-water = Bea un pahar cu apă.
reminder-stretch = Ridică-te și întinde-te.
# Scenes by time of day (1.5): machine-translated, pending native review.
scene-schedule-header = Schimbă automat
scene-schedule-hint = Trece la o scenă salvată la ore fixe — de exemplu Work la 09:00 în zilele lucrătoare. Nu cât timp editezi: atunci așteaptă.
scene-schedule-needs-scene = Salvează o scenă mai sus ca să treci la ea după un program.
scene-schedule-row = { $time } · { $days } → { $scene }
scene-schedule-every-day = în fiecare zi
scene-schedule-weekdays = în zilele lucrătoare
scene-schedule-weekends = în weekend
scene-schedule-at = La
scene-schedule-minute = Minut
scene-schedule-days = Zile
scene-schedule-scene = Scenă
scene-schedule-add = Adaugă
scene-schedule-delete = Șterge regula

# ── Avertismente persistente (D.5) ────────────────────────────────────
warning-global-hotkeys-unavailable = Scurtăturile globale nu s-au putut înregistra (tipic pe sesiune Wayland nativă). Meniul din tray și butonul ⚙ funcționează în continuare.
warning-hot-reload-disconnected = Procesul de reîncărcare la cald s-a oprit pe neașteptate; modificările pe config nu se vor aplica până la repornire.
# Machine-translated, pending native review.
warning-config-unreadable = Fișierul de configurare nu a putut fi citit, așa că s-a încărcat scena implicită. Originalul e păstrat alături ca config.toml.bak-corrupt.
warning-config-partly-unread = O parte din fișierul de configurare nu a putut fi citită — poate e de la o versiune mai nouă a animaEngine sau are o greșeală de scriere. Aplicația merge mai departe fără ea: personajele din ea sunt ascunse, iar setările sunt la valorile implicite, dar totul rămâne în fișier.
action-toggle-perf-overlay = Comută suprapunerea de performanță

# ── Panou "What's new" (D.7) ──────────────────────────────────────────
# 1.4 highlights: machine-translated, pending native review.
whats-new-header = Noutăți în 1.5
whats-new-alive = Personajele prind viață: atinge-le și lasă-le să se salute, să se joace de-a prinselea sau să se urmeze unele pe altele.
whats-new-your-day = Mementouri la o oră anume, un cronometru de concentrare, ora de culcare și ațipirea — și un salut când revii.
whats-new-editing = Anulează cu Ctrl+Z, selectează mai multe personaje deodată, grupează-le și aliniază-le.
whats-new-files = Scenele primesc nume, imagini și un program; partajează o scenă sau un singur personaj ori fă o copie de rezervă a tuturor într-un singur fișier.
whats-new-sound = Sunete la volumul dorit, cu un volum propriu pentru fiecare personaj, liniște la culcare și mute din tray sau dintr-o scurtătură.
whats-new-keyboard = Totul și din tastatură: Shift+F10 deschide meniul unui personaj, Ctrl+A le selectează pe toate, N trece de la unul la altul.

# ── Hint-uri onboarding noi (D.7) ─────────────────────────────────────
onboarding-keybindings = Apasă pe o combinație ca s-o elimini, sau pe Adaugă și apoi tastele, ca să înregistrezi una nouă.
onboarding-perf-overlay = Apasă Ctrl+Shift+` ca să deschizi suprapunerea de performanță.
appearance-reset-onboarding = Resetează hint-urile de bun venit

# ── Acțiuni stări goale (D.8) ─────────────────────────────────────────
scene-empty-action-browse-presets = Răsfoiește preseturi
library-empty-action-copy-path = Copiază calea

# ── Tooltips (D.9) ────────────────────────────────────────────────────
appearance-reset-onboarding-hint = Reactivează hint-urile descărcate și panoul "Noutăți".
appearance-about-header = Despre
about-version = animaEngine { $version }
about-licence = Software liber, sub licența MIT.
about-privacy = Nu face nicio conexiune la rețea: nimic din ce faci aici nu pleacă de pe acest calculator.
about-components = Construit cu { $count ->
        [one] { $count } componentă open-source
        [few] { $count } componente open-source
       *[other] { $count } de componente open-source
    }, fiecare sub licența ei.
about-licences-button = Licențe…
about-licences-title = Licențe
about-report-button = Copiază raportul de diagnostic
about-report-hint = Versiunea, sistemul, placa video și ultimele avertismente, fără căile fișierelor tale. Nu se trimite nimic: îl lipești unde ceri ajutor.
about-report-copied = Copiat — lipește-l în raportul de problemă.

# ── Portal shortcuts (T.3) ────────────────────────────────────────────
portal-denied-x11-fallback-toast = Permisiunea pentru scurtături a fost refuzată — folosim scurtăturile X11. Reîncearcă din tabul Scurtături.
portal-denied-native-toast = Permisiunea pentru scurtături a fost refuzată — meniul din tray și bindurile compositorului funcționează în continuare.

# ── Keybindings backend status (T.4) ─────────────────────────────────
keybindings-backend-label = Scurtături globale prin:
keybindings-backend-tooltip = Mecanismul care livrează cele trei scurtături globale (edit, ascundere, pauză) cât timp alte aplicații au focus. Stabilit la pornire; scurtăturile din aplicație nu sunt afectate.
keybindings-backend-portal-waiting = Desktop-ul (așteaptă aprobarea ta)
keybindings-backend-portal = Desktop-ul
keybindings-backend-grab = Aplicația însăși
keybindings-backend-grab-declined = Aplicația însăși (permisiunea pentru scurtături a fost refuzată)
keybindings-backend-compositor = Niciunul — atribuie taste în compositor sau folosește meniul din tray
keybindings-backend-tray = Niciunul — folosește meniul din tray
keybindings-portal-restart-hint = Schimbările de combinații se aplică la următoarea pornire (desktop-ul ține minte aprobarea).
keybindings-restart-hint = Schimbările de combinații se aplică la următoarea pornire.

# ── Monitor hotplug (T.9) ─────────────────────────────────────────────
monitor-unplugged-toast = { $n ->
        [0] Monitorul { $name } a fost deconectat.
        [one] Monitorul { $name } a fost deconectat — { $n } personaj fixat își urmează acum poziția.
        [few] Monitorul { $name } a fost deconectat — { $n } personaje fixate își urmează acum poziția.
       *[other] Monitorul { $name } a fost deconectat — { $n } de personaje fixate își urmează acum poziția.
    }
monitor-plugged-toast = Monitorul { $name } a fost conectat.

# ── Shimeji import (U.4) ──────────────────────────────────────────────
library-import-shimeji-header = Importă pachet Shimeji
library-import-shimeji-hint = Trage un folder de pachet peste suprapunere sau lipește calea aici. Sprite-urile se copiază în bibliotecă.
library-import-shimeji-button = Importă
shimeji-imported-toast = { $n ->
        [0] Importat { $name }
        [one] Importat { $name } ({ $n } parte sărită — vezi log-ul)
        [few] Importat { $name } ({ $n } părți sărite — vezi log-ul)
       *[other] Importat { $name } ({ $n } de părți sărite — vezi log-ul)
    }
shimeji-import-failed-toast = Import eșuat: { $reason }
shimeji-no-library-toast = Nu există rădăcină de bibliotecă — creează întâi { $path }.
crash-report-found-toast = Sesiunea anterioară s-a închis neașteptat. Raportul a fost salvat la { $path } — atașează-l unui issue pe GitHub.
fatal-start-graphics = animaEngine nu a putut porni: desenarea pe acest calculator a eșuat. Are nevoie de DirectX 12, Vulkan sau OpenGL de la driverul plăcii video; actualizarea driverului poate ajuta.
fatal-start-desktop = animaEngine nu a putut porni: nu și-a putut deschide fereastra.
fatal-stopped-graphics = animaEngine s-a oprit: desenarea pe acest calculator a eșuat și nu a mai putut reporni. Actualizarea driverului plăcii video poate ajuta.
fatal-stopped = animaEngine s-a oprit din cauza unei erori.
fatal-crash-report = Raportul a fost salvat la { $path } — atașează-l unui issue pe GitHub.
fatal-log = Detaliile sunt în log: { $path }

# ── Group composition hint (C.9) ──────────────────────────────────────
inspector-group-hint = Compus de grupul { $group }: { $transform }
# Multiple selection (1.5): machine-translated, pending native review.
inspector-multi-selected = { $count } selectate. Panoul acesta editează { $name }; tragerea, scurtăturile și meniul de clic dreapta se aplică tuturor.

# ── App-layer toasts (V.6 — F1 closure) ──────────────────────────────
toast-config-saved = Configurație salvată
# Hot-reload toasts: machine-translated, pending native review.
toast-config-reloaded = Configurație reîncărcată de pe disc
toast-config-reload-failed = Configurația nu a fost reîncărcată — fișierul e invalid sau încă se scrie. Scena curentă rămâne.
toast-config-reload-discarded = Configurația nu a fost reîncărcată — ai editat scena cât se încărca.
toast-save-failed = Salvarea a eșuat: { $error }
toast-rejected = Respins: { $reason }
toast-added = Adăugat { $name }
toast-load-failed = Încărcarea a eșuat: { $error }
toast-entity-load-failed = { $name }: { $error }
toast-theme-switched = Temă: { $theme }
toast-preset-entry-failed = Nu s-a putut adăuga intrarea din preset: { $error }
toast-preset-loaded = Preset încărcat: { $name }
toast-duplicated = Duplicat { $name }
# Multiple selection (1.5): machine-translated, pending native review.
toast-duplicated-many = Personaje duplicate: { $count }
toast-duplicate-failed = Duplicarea a eșuat: { $error }
toast-deleted = Șters { $name }
# Multiple selection (1.5): machine-translated, pending native review.
toast-deleted-many = Personaje șterse: { $count }
toast-copied = Copiat { $name }
toast-copied-many = Personaje copiate: { $count }
toast-cut = Decupat { $name }
toast-cut-many = Personaje decupate: { $count }
toast-pasted = Lipit { $name }
toast-pasted-many = Personaje lipite: { $count }
toast-paste-failed = Lipirea a eșuat: { $error }
toast-nothing-to-paste = Nimic de lipit: copiază întâi un personaj sau o imagine
pasted-image-name = Imagine lipită
toast-playback-resumed = Redare reluată
toast-playback-paused = Redare pe pauză
# Undo (1.5): machine-translated, pending native review.
toast-undone = Anulat
toast-redone = Refăcut
toast-nothing-to-undo = Nimic de anulat
toast-nothing-to-redo = Nimic de refăcut
inspector-wander-box = Cutie de hoinăreală
toast-perf-snapshot = Snapshot de performanță: { $path }
toast-perf-snapshot-failed = Snapshot-ul a eșuat: { $error }

# Why a file was not taken, presets, the tray's tooltip, demo names (1.5)
error-file-unreadable = Fișierul nu a putut fi citit: { $error }
error-not-a-file = Acesta nu este un fișier.
error-image-unreadable = { $name } nu poate fi citit ca imagine: fișierul poate fi deteriorat sau nu e de tipul pe care îl spune numele.
error-video-unreadable = { $name } nu poate fi redat ca video: fișierul poate fi deteriorat sau nu e un MP4 cu H.264.
error-folder-no-frames = { $name } nu conține cadre PNG. Un folder se adaugă ca o singură animație, cu fișierele PNG în ordinea numelor.
error-file-too-big = Fișierul are { $size } MB; se pot adăuga cel mult { $max } MB.
error-file-type = Fișierele .{ $ext } nu pot fi afișate; PNG, JPEG, GIF, WebP și MP4 pot.
error-file-no-extension = Numele fișierului nu are o extensie care să spună ce este; pot fi afișate PNG, JPEG, GIF, WebP și MP4.
error-asset-not-found = Nu a fost găsit: { $path }
error-not-a-folder = Nu este un dosar: { $path }
error-no-frames = Nicio imagine în { $path }
error-image-too-large = Imaginea are { $width }×{ $height }; se pot afișa cel mult { $max }×{ $max }.
error-share-too-big = Scena depășește { $max } MB, prea mult ca să fie partajată într-un singur fișier.
error-backup-too-big = Totul la un loc depășește { $max } MB, prea mult pentru o singură copie de rezervă.
error-picture-not-shareable = { $path } nu este o imagine care poate fi partajată.
error-file-over = Fișierul depășește { $max } MB.
error-not-a-scene-file = Aceasta nu este o scenă sau un personaj din animaEngine.
error-not-a-backup = Aceasta nu este o copie de rezervă animaEngine.
error-file-damaged = Fișierul este deteriorat sau nu a fost creat de animaEngine.
error-file-newer = A fost creat de o versiune mai nouă a animaEngine; actualizează aplicația ca să îl deschizi.
error-too-many-characters = Pot fi cel mult { $max ->
        [one] { $max } personaj
        [few] { $max } personaje
       *[other] { $max } de personaje
    } pe ecran: șterge câteva ca să adaugi altele.
shimeji-no-actions = Pachetul nu are actions.xml în dosarul conf.
shimeji-no-idle = Pachetul nu are o poziție de repaus (o acțiune Stay).
shimeji-not-utf8 = XML-ul pachetului nu este în UTF-8; pachetele în Shift-JIS nu pot fi citite.
shimeji-too-big = Pachetul este prea mare: cel mult { $sprites } imagini și { $max } MiB.
tray-tooltip = Clic dreapta pentru opțiuni
preset-cozy-companion = Prieten liniștit
preset-cozy-companion-about = O fantomă blândă care rătăcește liniștită în dreapta.
preset-productivity-zen = Zen productiv
preset-productivity-zen-about = Un slime și o inimă, nemișcate, într-un colț liniștit.
preset-halloween-party = Petrecere de Halloween
preset-halloween-party-about = Trei fantome mărșăluiesc de-a lungul marginii de jos.
preset-birthday-confetti = Confetti de ziua ta
preset-birthday-confetti-about = Plouă cu inimi și stele. Gravitație pornită.
preset-studio-session = Sesiune în studio
preset-studio-session-about = Toate cele cinci personaje demo, răspândite pe desktop.
preset-cursor-follower = După cursor
preset-cursor-follower-about = O pisică te urmează oriunde merge mouse-ul.
preset-meadow-friends = Prietenii din poiană
preset-meadow-friends-about = Un iepuraș, o broscuță, un roboțel, un nor și o ciupercă, fiecare cu treaba lui.
preset-companion = Prieten
preset-zen-slime = Slime zen
preset-zen-heart = Inimă zen
preset-ghost-n = Fantoma { $n }
demo-ghost = Fantomă
demo-slime = Slime
demo-heart = Inimă
demo-star = Stea
demo-cat = Pisică
demo-bunny = Iepuraș
demo-frog = Broscuță
demo-robot = Roboțel
demo-cloud = Nor
demo-mushroom = Ciupercă
demo-name = { $name } (demo)
scene-shared-unnamed = Scenă partajată
