# Polski — tłumaczenie bazowe. Wymaga przeglądu native speakera.

app-name = animaEngine

settings-tab-inspector = Inspektor
settings-tab-scene = Scena
settings-tab-appearance = Wygląd
entity-count-zero = Brak postaci
entity-count-singular = { $n } postać
entity-count-plural = { $n ->
        [few] { $n } postacie
       *[many] { $n } postaci
    }

inspector-section-position = Pozycja
inspector-section-appearance = Wygląd
inspector-section-animation = Animacja
animation-easing-label = Wygładzanie
easing-linear = Liniowe
easing-ease-in-quad = Płynne wejście
easing-ease-out-quad = Płynne wyjście
easing-ease-in-out-quad = Płynne wejście/wyjście
easing-sine = Sinus
easing-bounce-out = Odbicie
inspector-section-behavior = Zachowanie
inspector-section-talk = Mówi
inspector-talk-hint = Jedno zdanie w wierszu. Stuknięcie postaci w trybie edycji sprawia, że powie jedno, a może też odezwać się sama.
inspector-talk-placeholder = Cześć!
inspector-talk-pace = Odzywa się
inspector-talk-only-poked = Tylko po stuknięciu
inspector-talk-every = Mniej więcej co { $minutes } min
inspector-talk-say-now = Powiedz jedno teraz
placeholders-hint = W kwestii { $time }, { $day }, { $date } i { $name } są uzupełniane w chwili jej wypowiedzenia.
placeholder-date = { $day } { $month }
weekday-0 = niedziela
weekday-1 = poniedziałek
weekday-2 = wtorek
weekday-3 = środa
weekday-4 = czwartek
weekday-5 = piątek
weekday-6 = sobota
month-1 = stycznia
month-2 = lutego
month-3 = marca
month-4 = kwietnia
month-5 = maja
month-6 = czerwca
month-7 = lipca
month-8 = sierpnia
month-9 = września
month-10 = października
month-11 = listopada
month-12 = grudnia
inspector-sound-label = Dźwięk przy dotknięciu
inspector-sound-none = Brak
inspector-sound-play = Odtwórz
inspector-sound-hint = Pliki dźwiękowe (.ogg, .wav, .flac, .mp3) umieszczone w { $path } pojawią się tutaj.
inspector-bubble-colour = Kolor dymku
inspector-bubble-size = Rozmiar tekstu
inspector-bubble-reset = Domyślny
inspector-hours-label = Tylko o określonych godzinach
inspector-hours-hint = Poza tymi godzinami postaci nie ma na ekranie — duch nocą, słońce za dnia. W trybie edycji są wszystkie, żeby można je było edytować.
inspector-hours-from = od
inspector-hours-to = do
inspector-visible = Widoczny
inspector-gravity = Grawitacja
inspector-scale = Skala
inspector-behavior-speed = Prędkość
inspector-follow-target = Podąża za
inspector-follow-distance = Odległość
inspector-follow-nobody = (nikim)
inspector-follow-none-free = Nie ma za kim podążać: innych nie ma albo już podążają za tą postacią.
inspector-tag-partner = Bawi się z
inspector-tag-hint = Gonią się przez chwilę — kto jest berkiem, biegnie za drugim — a potem odpoczywają półtorej minuty. Druga postać nie potrzebuje własnych ustawień.
inspector-behavior-comfort = Dystans komfortu
inspector-behavior-amplitude = Amplituda
inspector-behavior-period = Okres
inspector-double-click-reset-hint = Kliknij dwukrotnie, aby przywrócić wartość domyślną.
inspector-opacity = Krycie
inspector-fps = FPS
inspector-playing = Odtwarzanie
inspector-x = X
inspector-y = Y
inspector-z-index = z-index
inspector-nothing-selected-headline = Nic nie wybrano
inspector-nothing-selected-hint = Kliknij postać w zakładce Scena lub naciśnij N, aby przechodzić między postaciami.

behavior-idle = Bezczynny
behavior-walk = Chodzi
behavior-follow = Podąża za kursorem
behavior-follow-edit-mode-only = Ten pulpit podaje aplikacji położenie kursora tylko w trybie edycji: poza nim postać idzie tam, gdzie kursor był ostatnio.
behavior-follow-character = Podążaj za postacią
behavior-play-tag = Bawi się w berka
behavior-wander = Ograniczona wędrówka
behavior-bounce = Odbicie
behavior-bounce-axis = Oś
behavior-bounce-horizontal = Poziomo
behavior-bounce-vertical = Pionowo
behavior-bounce-both = Oba (okrąg)
behavior-script = Skrypt
behavior-script-path-label = Ścieżka
behavior-script-path-hint = Względem twojej biblioteki zasobów — { $path }
behavior-script-params = Parametry
behavior-script-param-name = nazwa
behavior-script-add-param = Dodaj
behavior-script-remove-param = Usuń ten parametr
script-failed-toast = Skrypt zachowania { $script } zawiódł: { $error }
sound-failed-toast = Nie udało się odtworzyć dźwięku { $sound }: { $error }

scene-empty-headline = Pusta scena
scene-empty-hint = Przeciągnij plik PNG / GIF / WebP / MP4 na nakładkę — lub wypróbuj preset poniżej.
scene-drop-hint = Przeciągnij plik PNG / GIF / WebP na nakładkę, aby dodać postać.
scene-character-hidden = { $name } (ukryta)
# "Add file…" (1.4): machine-translated, pending native review.
scene-add-file = Dodaj plik…
scene-add-file-tooltip = Wybierz obrazy lub filmy do dodania jako postacie.
scene-paste = Wklej
scene-paste-tooltip = Dodaje skopiowane postacie do tej sceny. Skopiowane: { $count }
scene-paste-empty = Wklej obraz lub pliki skopiowane gdzie indziej albo postacie: zaznacz je i naciśnij Ctrl+C lub kliknij je prawym przyciskiem i wybierz Kopiuj, w tej scenie lub innej.
file-chooser-title = Dodaj postacie
file-chooser-filter = Obrazy i filmy
share-chooser-title = Udostępnij scenę
gif-chooser-title = Zapisz GIF
character-chooser-title = Udostępnij postać
backup-chooser-title = Kopia zapasowa animaEngine
restore-chooser-title = Przywróć kopię zapasową
restore-chooser-filter = Kopie zapasowe animaEngine
import-chooser-title = Importuj scenę
import-chooser-filter = Sceny i postacie animaEngine
file-chooser-unavailable-toast = Nie udało się otworzyć okna wyboru plików. Wymaga ono xdg-desktop-portal.
scene-presets-header = Presety
scene-groups-header = Grupy
scene-characters-header = Postacie
scene-together-header = Razem
scene-preset-append = Dodaj
scene-preset-replace = Zastąp
scene-preset-replace-tooltip = Wyczyści obecną scenę przed dodaniem

monitor-section-header = Monitory
monitor-mode-label = Dystrybucja
monitor-mode-per-monitor = Na każdym monitorze
monitor-mode-span = Rozciągnij na wszystkich monitorach
monitor-mode-span-unsupported = W tym backendzie jedna nakładka nie może objąć kilku monitorów — użyj trybu na monitor.
monitor-mode-single = Pojedynczy monitor
scene-window-awareness = Ląduj na oknach (X11)
scene-window-awareness-tooltip = Postacie z włączoną fizyką lądują na górnych krawędziach otwartych okien i chodzą po nich. Tylko sesje X11 — Wayland nie udostępnia pozycji okien, więc tam to nic nie robi.
scene-window-awareness-unavailable = Niedostępne w natywnym Waylandzie — żaden protokół nie udostępnia pozycji okien.
monitor-pin-label = Przypnij do monitora
monitor-pin-auto = Auto (śledź pozycję)
monitor-pinned-toast = Postać przypięta do { $name }
monitor-pin-cleared-toast = Postać teraz śledzi swoją pozycję
monitor-no-monitors-detected = Nie wykryto żadnych monitorów

appearance-theme-header = Motyw
appearance-theme-label = Motyw
appearance-language-header = Język
appearance-language-no-font = Brak zainstalowanej czcionki dla tego pisma — zainstaluj najpierw pakiet Noto CJK.
theme-dark = Ciemny
theme-light = Jasny
theme-dark-hc = Ciemny · Wysoki kontrast
theme-light-hc = Jasny · Wysoki kontrast

onboarding-tabs = Ustawienia rozłożone są na pięciu kartach — Inspektor, Scena, Biblioteka, Wygląd, Skróty.
onboarding-quick-toggles = Wskazówka: V przełącza widoczność, G grawitację — bez otwierania tego panelu.
onboarding-theme = Motywy stosują się natychmiast — bez restartu.
onboarding-coach-step1 = Witaj! Twoje postacie żyją na pulpicie. Kliknij koło zębate w prawym górnym rogu, aby wejść w tryb edycji.
onboarding-coach-step1-hidden-button = Witaj! Twoje postacie żyją na pulpicie. Naciśnij { $edit }, aby wejść w tryb edycji, albo użyj zasobnika lub uruchom animaEngine ponownie z listy aplikacji.
onboarding-coach-step2 = Upuść PNG, GIF, WebP lub MP4 w dowolnym miejscu ekranu, aby dodać go jako postać. Panel boczny edytuje wszystko, co zaznaczysz.
onboarding-coach-step3 = { $palette } otwiera paletę poleceń. { $edit } przełącza tryb edycji z dowolnego miejsca, { $hide } ukrywa nakładkę.
onboarding-coach-next = Dalej
onboarding-coach-skip = Pomiń przewodnik
onboarding-coach-done = Rozumiem
first-run-title = Witaj w animaEngine
first-run-intro = Wybierz, kto zamieszka na twoim pulpicie. Wszystko to możesz później zmienić w ustawieniach.
first-run-characters = Postacie
first-run-characters-hint = Kliknij jedną, aby postawić ją na pulpicie albo z niego zdjąć.
first-run-preset = Albo zacznij od sceny
first-run-preset-pick = Wybierz scenę
first-run-continue = Dalej
palette-replace-row = Zastąp scenę przez: { $preset }
palette-append-row = Dodaj preset: { $preset }
palette-footer-hint = Esc zamyka · Ctrl+K przełącza · ↑↓ + Enter wybiera
onboarding-dismiss = Zamknij

menu-duplicate = Duplikuj
menu-copy = Kopiuj
menu-save-gif = Zapisz jako GIF…
menu-share-character = Udostępnij postać…
menu-cut = Wytnij
menu-reset-transform = Resetuj transformację
menu-toggle-gravity = Przełącz grawitację
menu-bring-forward = Przenieś na wierzch
menu-send-backward = Wyślij na spód
menu-delete = Usuń

toggle-enter-edit = Wejdź w tryb edycji
toggle-exit-edit = Wyjdź z trybu edycji

# Palette placeholder (1.4): machine-translated, pending native review.
palette-search-placeholder = Wpisz, aby wyszukać akcje, motywy i presety…
palette-switch-theme = Przełącz na motyw { $theme }

settings-tab-library = Biblioteka

# Asset library tab
library-empty-headline = Brak zindeksowanych zasobów
library-empty-hint = Wrzuć pliki do { $path } lub ustaw ANIMA_ASSETS_DIR.
library-no-asset-root = Nie znaleziono katalogu zasobów. Utwórz go w { $path }
library-search-placeholder = Szukaj zasobów…
library-no-match = Nic nie pasuje do wyszukiwania
library-add-to-scene = Dodaj do sceny
library-builtin-header = Wbudowane postacie
library-builtin-hint = Narysowane przez samą aplikację. Kliknij jedną, aby dodać ją do sceny.
library-kind-image = Obraz
library-kind-animated = Animowane
library-kind-video = Wideo
library-asset-added-toast = Dodano { $name } do sceny
library-count = { $n ->
        [one] Zindeksowano { $n } zasób
        [few] Zindeksowano { $n } zasoby
       *[many] Zindeksowano { $n } zasobów
    }

# ── Keybindings tab (D.1) — placeholder pending D.4 native-speaker audit
settings-tab-keybindings = Skróty
keybindings-unbound = (nieprzypisany)
keybindings-add = Dodaj
keybindings-recording = Naciśnij kombinację… (Esc anuluje)
keybindings-conflict = Konflikt z { $action }
keybindings-reset-all = Przywróć wszystkie wartości domyślne
keybindings-reset-one = Przywróć domyślne
keybindings-remove-chord = Usuń ten skrót
keybindings-help = Własne skróty są zapisywane w config.toml
# Modifier names as this language's keyboards print them. Display only:
# config.toml always stores the English names. Kept in English unless
# the convention is certain; see R39 in docs/runtime-findings.md.
key-mod-ctrl = Ctrl
key-mod-shift = Shift
key-mod-alt = Alt
key-mod-super = Super
key-escape = Esc
key-space = Spacja
key-tab = Tab
key-enter = Enter
key-backspace = Backspace
key-delete = Del
key-home = Home
key-end = End
key-page-up = PgUp
key-page-down = PgDn

# ── Action labels (D.1.7) — placeholder pending D.4 native-speaker audit
action-toggle-edit-mode = Przełącz tryb edycji
action-hide-overlay = Ukryj / pokaż nakładkę
action-pause-all = Wstrzymaj wszystkie animacje
action-toggle-focus = Uruchom lub zatrzymaj minutnik skupienia
action-toggle-snooze = Drzemka 15 minut lub pobudka
action-toggle-mute = Wycisz lub włącz dźwięki
action-quit-with-save = Zakończ (zapisz konfigurację)
action-save-now = Zapisz konfigurację teraz
action-open-command-palette = Paleta poleceń
# Undo (1.5): machine-translated, pending native review.
action-undo = Cofnij
action-redo = Ponów

# Groups (1.5): machine-translated, pending native review.
action-group-selected = Grupuj zaznaczenie
action-ungroup-selected = Rozgrupuj zaznaczenie
menu-group = Grupuj
menu-ungroup = Rozgrupuj
group-default-name = Grupa { $number }
group-copy-name = { $name } (kopia)
toast-grouped = Zgrupowano jako { $name }
toast-ungrouped = Rozwiązane grupy: { $count }
toast-nothing-to-ungroup = Nic z zaznaczenia nie należy do grupy
scene-groups-empty-hint = Zaznacz kilka postaci i naciśnij Ctrl+G albo kliknij je prawym przyciskiem i wybierz Grupuj.
scene-group-members = Postacie: { $count }
scene-group-select-tooltip = Zaznacz postacie z tej grupy
scene-group-rename = Zmień nazwę grupy
scene-group-show = Pokaż grupę
scene-group-hide = Ukryj grupę
scene-group-ungroup = Rozgrupuj — postacie zostają

# Arrange and snap (1.5): machine-translated, pending native review.
arrange-align-left = Wyrównaj lewe krawędzie
arrange-align-center = Wyśrodkuj na jednej pionowej linii
arrange-align-right = Wyrównaj prawe krawędzie
arrange-align-top = Wyrównaj górne krawędzie
arrange-align-middle = Wyśrodkuj na jednej poziomej linii
arrange-align-bottom = Wyrównaj dolne krawędzie
arrange-distribute-horizontally = Rozłóż równo w poziomie
arrange-distribute-vertically = Rozłóż równo w pionie
scene-snap = Przyciągaj podczas przeciągania
scene-snap-tooltip = Krawędzie i środki przyciągają się do krawędzi i środków ekranów oraz innych postaci. Przytrzymaj Alt podczas przeciągania, by umieszczać swobodnie.
scene-bump = Postacie zderzają się ze sobą
scene-bump-tooltip = Przy włączonej grawitacji (G) postacie lądują sobie na głowach, a chodzące zawracają, gdy się spotkają.
scene-greet = Postacie witają się, gdy się spotkają
scene-greet-tooltip = Dwie, które się zbliżą — idąc, podążając za sobą, lądując jedna na drugiej — przystają na chwilę i witają się, z serduszkiem. Nie za często.
greet-hi = Cześć!
greet-hello = Hej!
greet-hey = Dzień dobry!

action-cycle-entity = Przejdź do następnej postaci
action-select-all = Zaznacz wszystkie postacie
action-open-context-menu = Otwórz menu zaznaczenia
action-delete-selected = Usuń zaznaczoną postać
action-nudge-up = Przesuń zaznaczenie w górę
action-nudge-down = Przesuń zaznaczenie w dół
action-nudge-left = Przesuń zaznaczenie w lewo
action-nudge-right = Przesuń zaznaczenie w prawo
action-center-on-screen = Wyśrodkuj zaznaczenie na ekranie
action-toggle-visible = Przełącz widoczność
action-toggle-gravity = Przełącz grawitację
action-toggle-playback = Odtwarzaj/wstrzymaj
action-duplicate-selected = Duplikuj zaznaczenie
action-copy-selected = Kopiuj zaznaczenie
action-cut-selected = Wytnij zaznaczenie
action-paste = Wklej
action-reset-transform = Zresetuj skalę / nieprzezroczystość
action-bring-forward = Przenieś zaznaczenie do przodu
action-send-backward = Przenieś zaznaczenie do tyłu
action-fps-up = Zwiększ FPS
action-fps-down = Zmniejsz FPS
action-opacity-up = Zwiększ nieprzezroczystość
action-opacity-down = Zmniejsz nieprzezroczystość
action-cycle-monitor = Przełącz przypięcie do monitora
action-show-entity-info = Pokaż informacje o postaci
action-show-help = Pokaż pomoc klawiatury

# ── Accessibility section (D.3) — placeholder pending D.4 native-speaker audit
appearance-accessibility-header = Dostępność
appearance-accesskit-label = Obsługa czytników ekranu
# Screen readers (1.4): machine-translated, pending native review.
appearance-accesskit-hint = Pozwala czytnikom ekranu (Orca i innym, przez AT-SPI) czytać i obsługiwać panele. Wyłączone — czytnik ekranu widzi puste okno. Uwaga: gdy czytnik działa, tekst wpisywany w panelach trafia na magistralę AT-SPI, gdzie może go odczytać każdy proces twojego użytkownika.
# Machine-translated, pending native review.
appearance-accesskit-unsupported = Czytniki ekranu nie są jeszcze obsługiwane w tym systemie.
appearance-reduced-motion-label = Ogranicz ruch
appearance-reduced-motion-hint = Pomija przejścia interfejsu (wysuwanie panelu, przenikanie, wyskakiwanie palety) i zatrzymuje dekoracyjne bujanie. Animacje przekazujące stan nadal działają.
appearance-reduced-motion-desktop = Włączone, bo twój pulpit prosi o mniej ruchu.
appearance-large-bubbles-label = Duży tekst w dymkach
appearance-large-bubbles-hint = Tekst we wszystkich dymkach jest większy, do czytania z daleka lub przy słabym wzroku.
appearance-hover-startle-label = Płoszenie po najechaniu
appearance-hover-startle-hint = Maskotki uciekają przed kursorem, gdy się zbliża. Śledzenie kursora działa tylko w X11, więc w natywnym Waylandzie reaguje to tylko w trybie edycji.
# Full-screen apps (1.5): machine-translated, pending native review.
appearance-fullscreen-label = Gdy aplikacja jest na pełnym ekranie
appearance-fullscreen-hint = Gry, filmy i prezentacje wypełniające ekran. Działa w X11 i na kompozytorach Wayland takich jak sway i Hyprland; w GNOME i KDE pod Waylandem tylko dla aplikacji działających przez XWayland.
appearance-apps-label = Ukrywaj też przy tych aplikacjach
appearance-apps-hint = Gdy jedna z nich jest oknem na pierwszym planie — rozmowa wideo, transmisja, gra — postacie się chowają, jak przy aplikacji na pełnym ekranie. X11 i kompozytory Wayland, takie jak sway i Hyprland; w GNOME i KDE pod Waylandem tylko aplikacje działające przez XWayland.
appearance-apps-remove = Usuń { $app }
appearance-apps-add = Dodaj otwartą aplikację…
appearance-apps-none-open = Nie jest otwarta żadna aplikacja widoczna dla tej sesji.
appearance-behind-windows-label = Za oknami
appearance-behind-windows-hint = Postacie żyją na pulpicie, pod oknami, a nie nad nimi. Tryb edycji wyciąga je na wierzch; gdy przycisk ⚙ jest zasłonięty, otwórz go przez { $edit } lub zasobnik.
appearance-tap-label = Postacie można stuknąć
appearance-tap-hint = Także poza trybem edycji: stuknięcie postaci ją szturcha — podskok i jej własne zdanie. Kliknięcia gdzie indziej nadal trafiają do okien, a aplikacja, w której piszesz, zachowuje klawiaturę.
appearance-toggle-button-label = Pokazuj przycisk ⚙
appearance-toggle-button-hint = Przycisk w prawym górnym rogu, który otwiera tryb edycji. Ukryty nie przyjmuje kliknięć: tryb edycji otworzysz przez { $edit }, z zasobnika albo uruchamiając animaEngine ponownie z listy aplikacji.
appearance-effects-label = Drobne efekty
appearance-effects-hint = Serduszka po dotknięciu postaci, obłoczek kurzu tam, gdzie któraś mocno wyląduje, i literki z, gdy zasypiają. Żadnych przy włączonym Ogranicz ruch.
appearance-bedtime-label = Pora snu
appearance-bedtime-hint = Postacie zasypiają w tych godzinach, niezależnie od tego, kto siedzi przy klawiaturze; tryb edycji budzi je na czas swojego trwania. Noc liczy się jako przerwa dla przypomnień.
appearance-moods-label = Nastrój według pory dnia
appearance-moods-hint = Rano żywsze, wieczorem wolniejsze — chód i animacja idą za zegarem — a przy włączonej porze snu ziewnięcie w pół godziny przed nią.
appearance-sounds-mute = Wycisz dźwięki
appearance-sounds-hint = Stuknięcia, przypomnienia, minutnik skupienia i skrypty. Po wyciszeniu nic nie słychać, a urządzenie dźwiękowe pozostaje zamknięte.
appearance-sounds-volume = Głośność
appearance-sounds-bedtime = Cisza w porze snu
appearance-sounds-bedtime-hint = Żadnych dźwięków, gdy postacie śpią w porze snu.
mood-yawn = *ziew*
appearance-bedtime-from = od
appearance-bedtime-to = do
fullscreen-hide = Ukryj postacie
fullscreen-pause = Wstrzymaj je
fullscreen-ignore = Niech działają dalej
# Pausing when away (1.5): machine-translated, pending native review.
appearance-away-label = Wstrzymaj, gdy mnie nie ma
appearance-away-hint = Bez myszy i klawiatury przez ten czas postacie zatrzymują się, lądują i zasypiają; następne działanie je budzi.
away-never = Nigdy
away-after-minutes = Po { $minutes } min
appearance-away-unavailable = Ta sesja nie potrafi rozpoznać, kiedy cię nie ma: potrzebny jest GNOME, prawdziwy serwer X albo kompozytor Wayland z powiadomieniami o bezczynności.
appearance-battery-label = Wstrzymaj na baterii
appearance-battery-hint = Postacie stoją w miejscu, gdy komputer działa na baterii.
appearance-frame-rate-label = Klatki na sekundę w ruchu
appearance-frame-rate-hint = Postać, która chodzi, skacze lub podąża za inną, przerysowuje całą nakładkę w każdej klatce. Przy 30 na sekundę karta graficzna ma o połowę mniej pracy, a postacie poruszają się tak samo szybko. Tryb edycji zawsze rysuje 60.
frame-rate-smooth = 60, najpłynniej
frame-rate-light = 30, lżej
frame-rate-light-on-battery = 30 na baterii, inaczej 60
appearance-welcome-label = Witaj mnie po powrocie
appearance-welcome-hint = Po chwili z dala od komputera postać wita cię po powrocie — „Dzień dobry!” po nocy. Nie w porze snu.
appearance-backup = Utwórz kopię zapasową…
appearance-backup-hint = Wszystko w jednym pliku — ustawienia, zapisane sceny i ich obrazy — do zachowania lub przeniesienia na inny komputer.
appearance-restore = Przywróć…
appearance-restore-hint = Przywróć kopię: jej sceny dochodzą do twoich, a jej ustawienia zastępują obecne (stare zostają w config.toml.before-restore).
welcome-back = Witaj z powrotem!
welcome-morning = Dzień dobry!
# Start at login (1.5): machine-translated, pending native review.
appearance-autostart-label = Uruchamiaj po zalogowaniu
appearance-autostart-hint = Uruchamia animaEngine po zalogowaniu do pulpitu.
appearance-autostart-reason = Aby uruchamiać animaEngine po zalogowaniu.
appearance-autostart-failed = Nie udało się zmienić: { $error }
# Named scenes (1.5): machine-translated, pending native review.
scene-scenes-header = Sceny
scene-scenes-hint = Zapisz to, co jest na ekranie, pod nazwą i wracaj do tego tutaj, z palety poleceń lub przez „Następna scena” w zasobniku.
scene-scene-name-hint = Nazwa sceny
scene-scene-save-new = Zapisz jako scenę
scene-scene-load-tooltip = Przełącz na tę scenę — Cofnij przełącza z powrotem
scene-scene-save-over = Zapisz to, co na ekranie, jako { $name }
scene-scene-share = Udostępnij { $name } jako jeden plik, razem z obrazami
scene-import = Importuj…
scene-import-tooltip = Otwórz scenę, którą ktoś ci udostępnił (plik .animascene). Można też upuścić plik na nakładkę.
scene-scene-delete = Usuń scenę
scene-scene-delete-confirm = Usunąć?
scene-scene-delete-cancel = Zostaw
scene-scene-save-failed = Nie zapisano: { $error }
scene-scene-delete-failed = Nie usunięto: { $error }
toast-scene-loaded = Scena: { $name }
toast-scene-partly-read = Niektórych postaci nie udało się odczytać — pochodzą z nowszej wersji albo zawierają literówki — więc je pominięto.
toast-scene-failed = Nie wczytano sceny: { $error }
toast-scene-shared = Scena gotowa do udostępnienia: { $path }
toast-scene-shared-scripts = Skrypty zachowań nie są udostępniane; postacie stojące w miejscu w pliku: { $count }
toast-scene-share-failed = Udostępnianie nie powiodło się: { $error }
toast-gif-saved = Zapisano GIF: { $path }
toast-gif-failed = Nie udało się zapisać GIF-a: { $error }
toast-character-shared = Postać gotowa do udostępnienia: { $path }
toast-character-shared-script = Skrypt zachowania nie jest udostępniany: w pliku postać stoi w miejscu.
toast-character-added = Dodano { $name }
toast-characters-added = Dodane postacie: { $count }
toast-backup-saved = Utworzono kopię: { $path }
toast-backup-failed = Kopia lub przywracanie nie powiodło się: { $error }
toast-restored = Przywrócono: ustawienia, i dodane sceny: { $count }
toast-scene-imported = Zaimportowano scenę: { $name }
toast-scene-import-failed = Import nie powiódł się: { $error }
toast-no-scenes = Brak zapisanych scen — zapisz jedną w karcie Scena.
palette-load-scene = Przełącz na scenę: { $name }
palette-snooze-minutes = { $minutes ->
        [one] Drzemka na { $minutes } minutę
        [few] Drzemka na { $minutes } minuty
       *[many] Drzemka na { $minutes } minut
    }
palette-focus-start = Uruchom minutnik skupienia
palette-focus-stop = Zatrzymaj minutnik skupienia
palette-snooze-morning = Drzemka do rana
tray-next-scene = Następna scena
tray-show-overlay = Pokaż nakładkę
tray-hide-overlay = Ukryj nakładkę
tray-snoozing-until = Drzemka do { $until }
tray-wake = Pobudka teraz
tray-quit = Zakończ
palette-mute = Wycisz dźwięki
palette-unmute = Włącz dźwięki
# Reminders (1.5): machine-translated, pending native review.
scene-reminders-header = Przypomnienia
scene-reminders-hint = Postać mówi to co jakiś czas, w dymku. Czas z dala od komputera liczy się jako przerwa i zaczyna odliczanie od nowa.
scene-focus-header = Minutnik skupienia
scene-focus-hint = Pracuj przez chwilę, a potem postać powie, że czas na przerwę — i kiedy wrócić. W tym czasie przypomnienia czekają. Także z palety poleceń lub przez „Uruchom minutnik skupienia” w zasobniku.
scene-focus-work = Praca
scene-focus-break = Przerwa
scene-focus-start = Uruchom
scene-focus-stop = Zatrzymaj
scene-focus-working = Skupienie do { $until }
scene-focus-on-break = Przerwa do { $until }
reminder-sound-label = Dźwięk przypomnień i minutnika skupienia
reminder-sound-none = Brak
reminder-sound-speaker = Dźwięk dotknięcia mówiącej postaci
reminder-notify-label = Także jako powiadomienia pulpitu
reminder-notify-hint = Przypomnienia i minutnik trafiają też do powiadomień pulpitu — od razu, gdy postaci nie widać, zamiast na nie czekać.
focus-said-started = Czas na skupienie — do { $until }.
focus-said-break = Przerwa! Wracamy o { $until }.
focus-said-back = Koniec przerwy — wracamy do pracy do { $until }.
scene-reminder-every = co { $minutes } min
scene-reminder-anyone = dowolna postać
scene-reminder-delete = Usuń przypomnienie
scene-reminder-text-hint = Co powiedzieć
scene-reminder-minutes = Co (minuty)
scene-reminder-timed = O określonej godzinie
scene-reminder-at = o
scene-reminder-on-date = w określonym dniu
scene-reminder-days = Dni
scene-reminder-date = Data
scene-reminder-who = Kto to mówi
scene-reminder-add = Dodaj przypomnienie
reminder-break = Czas na krótką przerwę!
reminder-water = Wypij szklankę wody.
reminder-stretch = Wstań i się rozciągnij.
# Scenes by time of day (1.5): machine-translated, pending native review.
scene-schedule-header = Przełączaj automatycznie
scene-schedule-hint = Przełączaj na zapisaną scenę o ustalonych godzinach — na przykład Praca o 09:00 w dni robocze. Nie podczas edycji: wtedy czeka.
scene-schedule-needs-scene = Zapisz scenę powyżej, aby przełączać na nią według harmonogramu.
scene-schedule-row = { $time } · { $days } → { $scene }
scene-schedule-every-day = codziennie
scene-schedule-weekdays = dni robocze
scene-schedule-weekends = weekendy
scene-schedule-at = O
scene-schedule-minute = Minuta
scene-schedule-days = Dni
scene-schedule-scene = Scena
scene-schedule-add = Dodaj
scene-schedule-delete = Usuń regułę

# ── Warning banners (D.5) — placeholder pending native-speaker audit
warning-global-hotkeys-unavailable = Nie udało się zarejestrować globalnych skrótów (typowe dla natywnej sesji Wayland). Menu w zasobniku i przycisk ⚙ nadal działają.
warning-hot-reload-disconnected = Proces przeładowywania na gorąco zatrzymał się niespodziewanie; trwające zmiany konfiguracji zadziałają dopiero po restarcie aplikacji.
# Machine-translated, pending native review.
warning-config-unreadable = Nie udało się odczytać pliku konfiguracji, więc wczytano domyślną scenę. Oryginał zachowano obok jako config.toml.bak-corrupt.
warning-config-partly-unread = Nie udało się odczytać części pliku konfiguracji — może pochodzi z nowszej wersji animaEngine albo zawiera literówkę. Aplikacja działa dalej bez niej: zawarte w niej postacie są ukryte, a ustawienia mają wartości domyślne, ale wszystko zostaje w pliku.
action-toggle-perf-overlay = Przełącz nakładkę wydajności

# ── What's new (D.7) — placeholder pending native-speaker audit
# 1.4 highlights: machine-translated, pending native review.
whats-new-header = Nowości w 1.5
whats-new-alive = Postacie ożywają: stuknij je, a będą się witać, bawić w berka albo podążać za sobą.
whats-new-your-day = Przypomnienia o określonej godzinie, minutnik skupienia, pora snu i drzemka — a po powrocie powitanie.
whats-new-editing = Cofaj zmiany Ctrl+Z, zaznaczaj kilka postaci naraz, grupuj je i wyrównuj.
whats-new-files = Sceny mają nazwy, obrazki i harmonogram; udostępnij scenę lub jedną postać albo zrób kopię zapasową wszystkiego w jednym pliku.
whats-new-sound = Dźwięki w wybranej głośności, z własną dla każdej postaci, ciszą w porze snu i wyciszaniem z zasobnika lub skrótem.
whats-new-keyboard = Wszystko także z klawiatury: Shift+F10 otwiera menu postaci, Ctrl+A zaznacza wszystkie, N przechodzi między nimi.
onboarding-keybindings = Kliknij skrót, aby go usunąć, albo Dodaj, a potem klawisze, aby nagrać nowy.
onboarding-perf-overlay = Naciśnij Ctrl+Shift+`, aby otworzyć nakładkę wydajności na żywo.
appearance-reset-onboarding = Przywróć wskazówki startowe

scene-empty-action-browse-presets = Przeglądaj presety
library-empty-action-copy-path = Skopiuj ścieżkę do schowka

appearance-reset-onboarding-hint = Przywraca zamknięte wskazówki i panel „Co nowego”.
appearance-about-header = O programie
about-version = animaEngine { $version }
about-licence = Wolne oprogramowanie na licencji MIT.
about-privacy = Nie łączy się z siecią: nic, co tu robisz, nie opuszcza tego komputera.
about-components = Zbudowano z { $count ->
        [one] { $count } komponentu open source
       *[other] { $count } komponentów open source
    }, każdego na własnej licencji.
about-licences-button = Licencje…
about-licences-title = Licencje
about-report-button = Kopiuj raport diagnostyczny
about-report-hint = Wersja, system, karta graficzna i ostatnie ostrzeżenia, bez ścieżek do twoich plików. Nic nie jest wysyłane: wklej go tam, gdzie prosisz o pomoc.
about-report-copied = Skopiowano — wklej go do zgłoszenia błędu.

# ── Portal shortcuts (T.3) ────────────────────────────────────────────
portal-denied-x11-fallback-toast = Odmówiono uprawnień do skrótów — w użyciu są skróty X11. Spróbuj ponownie z karty Skróty.
portal-denied-native-toast = Odmówiono uprawnień do skrótów — menu w zasobniku i skróty kompozytora nadal działają.

# ── Keybindings backend status (T.4) ─────────────────────────────────
keybindings-backend-label = Skróty globalne przez:
keybindings-backend-tooltip = Który mechanizm dostarcza trzy globalne skróty (edycja, ukrycie, pauza), gdy fokus mają inne aplikacje. Ustalane przy starcie; skróty wewnątrz aplikacji pozostają bez zmian.
keybindings-backend-portal-waiting = Pulpit (czeka na twoją zgodę)
keybindings-backend-portal = Pulpit
keybindings-backend-grab = Sama aplikacja
keybindings-backend-grab-declined = Sama aplikacja (odmówiono uprawnień do skrótów)
keybindings-backend-compositor = Brak — przypisz klawisze w kompozytorze albo użyj menu w zasobniku
keybindings-backend-tray = Brak — użyj menu w zasobniku
keybindings-portal-restart-hint = Zmiany skrótów zadziałają od następnego uruchomienia (pulpit pamięta twoją zgodę).
keybindings-restart-hint = Zmiany skrótów zadziałają od następnego uruchomienia.

# ── Monitor hotplug (T.9) ─────────────────────────────────────────────
monitor-unplugged-toast = { $n ->
        [0] Monitor { $name } odłączony.
        [one] Monitor { $name } odłączony — { $n } przypięta postać podąża teraz za swoją pozycją.
        [few] Monitor { $name } odłączony — { $n } przypięte postacie podążają teraz za swoimi pozycjami.
       *[many] Monitor { $name } odłączony — { $n } przypiętych postaci podąża teraz za swoimi pozycjami.
    }
monitor-plugged-toast = Monitor { $name } podłączony.

# ── Shimeji import (U.4) ──────────────────────────────────────────────
library-import-shimeji-header = Importuj paczkę Shimeji
library-import-shimeji-hint = Przeciągnij folder paczki na nakładkę albo wklej tu jego ścieżkę. Sprite’y zostaną skopiowane do biblioteki.
library-import-shimeji-button = Importuj
shimeji-imported-toast = { $n ->
        [0] Zaimportowano { $name }
        [one] Zaimportowano { $name } (pominięto { $n } część — zobacz log)
       *[many] Zaimportowano { $name } (pominięto { $n } części — zobacz log)
    }
shimeji-import-failed-toast = Import nie powiódł się: { $reason }
shimeji-no-library-toast = Brak folderu biblioteki — najpierw utwórz { $path }.
crash-report-found-toast = Poprzednia sesja zakończyła się awarią. Raport zapisano w { $path } — dołącz go do zgłoszenia na GitHubie.
fatal-start-graphics = Nie udało się uruchomić animaEngine: rysowanie na tym komputerze się nie powiodło. Potrzebuje DirectX 12, Vulkan lub OpenGL od sterownika grafiki; aktualizacja sterownika może pomóc.
fatal-start-desktop = Nie udało się uruchomić animaEngine: nie mógł otworzyć swojego okna.
fatal-stopped-graphics = animaEngine zatrzymał się: rysowanie na tym komputerze się nie powiodło i nie dało się go wznowić. Aktualizacja sterownika grafiki może pomóc.
fatal-stopped = animaEngine zatrzymał się z powodu błędu.
fatal-crash-report = Raport zapisano w { $path } — dołącz go do zgłoszenia na GitHubie.
fatal-log = Szczegóły są w logu: { $path }

# ── Group composition hint (C.9) ──────────────────────────────────────
inspector-group-hint = Złożone przez grupę { $group }: { $transform }
# Multiple selection (1.5): machine-translated, pending native review.
inspector-multi-selected = Zaznaczone: { $count }. Ten panel edytuje { $name }; przeciąganie, skróty i menu prawego przycisku działają na wszystkie.

# ── App-layer toasts (V.6 — F1 closure) ──────────────────────────────
toast-config-saved = Konfiguracja zapisana
# Hot-reload toasts: machine-translated, pending native review.
toast-config-reloaded = Konfiguracja wczytana ponownie z dysku
toast-config-reload-failed = Konfiguracja nie została wczytana ponownie — plik jest nieprawidłowy lub wciąż zapisywany. Bieżąca scena pozostaje.
toast-config-reload-discarded = Konfiguracja nie została wczytana ponownie — scena została zmieniona podczas wczytywania.
toast-save-failed = Zapis nie powiódł się: { $error }
toast-rejected = Odrzucono: { $reason }
toast-added = Dodano { $name }
toast-load-failed = Wczytywanie nie powiodło się: { $error }
toast-entity-load-failed = { $name }: { $error }
toast-theme-switched = Motyw: { $theme }
toast-preset-entry-failed = Nie udało się dodać pozycji presetu: { $error }
toast-preset-loaded = Wczytano preset: { $name }
toast-duplicated = Zduplikowano { $name }
# Multiple selection (1.5): machine-translated, pending native review.
toast-duplicated-many = Zduplikowane postacie: { $count }
toast-duplicate-failed = Duplikowanie nie powiodło się: { $error }
toast-deleted = Usunięto { $name }
# Multiple selection (1.5): machine-translated, pending native review.
toast-deleted-many = Usunięte postacie: { $count }
toast-copied = Skopiowano { $name }
toast-copied-many = Skopiowane postacie: { $count }
toast-cut = Wycięto { $name }
toast-cut-many = Wycięte postacie: { $count }
toast-pasted = Wklejono { $name }
toast-pasted-many = Wklejone postacie: { $count }
toast-paste-failed = Wklejanie nie powiodło się: { $error }
toast-nothing-to-paste = Nie ma nic do wklejenia: najpierw skopiuj postać lub obraz
pasted-image-name = Wklejony obraz
toast-playback-resumed = Odtwarzanie wznowione
toast-playback-paused = Odtwarzanie wstrzymane
# Undo (1.5): machine-translated, pending native review.
toast-undone = Cofnięto
toast-redone = Ponowiono
toast-nothing-to-undo = Nie ma nic do cofnięcia
toast-nothing-to-redo = Nie ma nic do ponowienia
inspector-wander-box = Obszar wędrówki
toast-perf-snapshot = Migawka wydajności: { $path }
toast-perf-snapshot-failed = Migawka nie powiodła się: { $error }

# Why a file was not taken, presets, the tray's tooltip, demo names (1.5)
error-file-unreadable = Nie udało się odczytać pliku: { $error }
error-not-a-file = To nie jest plik.
error-image-unreadable = Nie można odczytać { $name } jako obrazu: plik może być uszkodzony albo nie jest tym, na co wskazuje nazwa.
error-video-unreadable = Nie można odtworzyć { $name } jako wideo: plik może być uszkodzony albo nie jest plikiem MP4 z H.264.
error-folder-no-frames = { $name } nie zawiera klatek PNG. Folder jest dodawany jako jedna animacja, z plikami PNG w kolejności nazw.
error-file-too-big = Plik ma { $size } MB; można dodać najwyżej { $max } MB.
error-file-type = Plików .{ $ext } nie można wyświetlić; PNG, JPEG, GIF, WebP i MP4 można.
error-file-no-extension = Nazwa pliku nie ma rozszerzenia, które mówi, czym jest; można wyświetlić PNG, JPEG, GIF, WebP i MP4.
error-asset-not-found = Nie znaleziono: { $path }
error-not-a-folder = To nie jest folder: { $path }
error-no-frames = Brak obrazów w { $path }
error-image-too-large = Obraz ma { $width }×{ $height }; można wyświetlić najwyżej { $max }×{ $max }.
error-share-too-big = Scena przekracza { $max } MB — za duża, by udostępnić ją jako jeden plik.
error-backup-too-big = Całość przekracza { $max } MB — za dużo na jedną kopię.
error-picture-not-shareable = { $path } nie jest obrazem, który można udostępnić.
error-file-over = Plik przekracza { $max } MB.
error-not-a-scene-file = To nie jest scena ani postać z animaEngine.
error-not-a-backup = To nie jest kopia z animaEngine.
error-file-damaged = Plik jest uszkodzony albo nie został utworzony przez animaEngine.
error-file-newer = Utworzyła go nowsza wersja animaEngine; zaktualizuj, aby go otworzyć.
error-too-many-characters = Na ekranie może być najwyżej { $max } postaci: usuń kilka, aby dodać kolejne.
shimeji-no-actions = Pakiet nie ma pliku actions.xml w folderze conf.
shimeji-no-idle = Pakiet nie ma pozy spoczynkowej (akcji Stay).
shimeji-not-utf8 = XML pakietu nie jest w UTF-8; pakietów w Shift-JIS nie można odczytać.
shimeji-too-big = Pakiet jest za duży: najwyżej { $sprites } obrazów i { $max } MiB.
tray-tooltip = Kliknij prawym przyciskiem, aby zobaczyć opcje
preset-cozy-companion = Przytulny towarzysz
preset-cozy-companion-about = Jeden łagodny duch cicho wędruje po prawej stronie.
preset-productivity-zen = Produktywne zen
preset-productivity-zen-about = Glut i serce, nieruchome, w cichym kącie.
preset-halloween-party = Impreza halloweenowa
preset-halloween-party-about = Trzy duchy maszerują wzdłuż dolnej krawędzi.
preset-birthday-confetti = Urodzinowe konfetti
preset-birthday-confetti-about = Deszcz serc i gwiazd. Grawitacja włączona.
preset-studio-session = Sesja w studiu
preset-studio-session-about = Wszystkich pięć postaci demo rozrzuconych po pulpicie.
preset-cursor-follower = Za kursorem
preset-cursor-follower-about = Kot podąża wszędzie za twoją myszą.
preset-meadow-friends = Przyjaciele z łąki
preset-meadow-friends-about = Króliczek, żabka, robot, chmurka i grzybek, każde zajęte czymś swoim.
preset-companion = Towarzysz
preset-zen-slime = Glut zen
preset-zen-heart = Serce zen
preset-ghost-n = Duch { $n }
demo-ghost = Duch
demo-slime = Glut
demo-heart = Serce
demo-star = Gwiazda
demo-cat = Kot
demo-bunny = Króliczek
demo-frog = Żabka
demo-robot = Robot
demo-cloud = Chmurka
demo-mushroom = Grzybek
demo-name = { $name } (demo)
scene-shared-unnamed = Udostępniona scena
