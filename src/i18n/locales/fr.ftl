# Français — traduction de base. Relecture par locuteur natif à faire.

app-name = animaEngine

settings-tab-inspector = Inspecteur
settings-tab-scene = Scène
settings-tab-appearance = Apparence
entity-count-zero = Aucun personnage
entity-count-singular = { $n } personnage
entity-count-plural = { $n } personnages

inspector-section-position = Position
inspector-section-appearance = Apparence
inspector-section-animation = Animation
animation-easing-label = Interpolation
easing-linear = Linéaire
easing-ease-in-quad = Entrée douce
easing-ease-out-quad = Sortie douce
easing-ease-in-out-quad = Entrée/sortie douce
easing-sine = Sinus
easing-bounce-out = Rebond
inspector-section-behavior = Comportement
inspector-section-talk = Dit
inspector-talk-hint = Une phrase par ligne. Une touche sur le personnage en mode édition lui en fait dire une, et il peut aussi parler de lui-même.
inspector-talk-placeholder = Coucou !
inspector-talk-pace = Parle
inspector-talk-only-poked = Seulement si on le touche
inspector-talk-every = Environ toutes les { $minutes } min
inspector-talk-say-now = En dire une maintenant
placeholders-hint = Dans une réplique, { $time }, { $day }, { $date } et { $name } sont remplis au moment où elle est dite.
placeholder-date = { $day } { $month }
weekday-0 = dimanche
weekday-1 = lundi
weekday-2 = mardi
weekday-3 = mercredi
weekday-4 = jeudi
weekday-5 = vendredi
weekday-6 = samedi
month-1 = janvier
month-2 = février
month-3 = mars
month-4 = avril
month-5 = mai
month-6 = juin
month-7 = juillet
month-8 = août
month-9 = septembre
month-10 = octobre
month-11 = novembre
month-12 = décembre
inspector-sound-label = Son au toucher
inspector-sound-none = Aucun
inspector-sound-play = Écouter
inspector-sound-hint = Les fichiers son (.ogg, .wav, .flac, .mp3) placés dans { $path } apparaissent ici.
inspector-bubble-colour = Couleur de la bulle
inspector-bubble-size = Taille du texte
inspector-bubble-reset = Par défaut
inspector-hours-label = Seulement à certaines heures
inspector-hours-hint = En dehors de ces heures, il n’est pas à l’écran — le fantôme la nuit, le soleil le jour. En mode édition, tout le monde est là, pour être modifié.
inspector-hours-from = de
inspector-hours-to = à
inspector-visible = Visible
inspector-gravity = Gravité
inspector-scale = Échelle
inspector-behavior-speed = Vitesse
inspector-follow-target = Suit
inspector-follow-distance = Distance
inspector-follow-nobody = (personne)
inspector-follow-none-free = Personne à suivre : les autres sont absents ou suivent déjà celui-ci.
inspector-tag-partner = Joue avec
inspector-tag-hint = Ils se poursuivent un moment — celui qui est le chat court après l’autre — puis se reposent une minute et demie. L’autre n’a besoin d’aucun réglage.
inspector-behavior-comfort = Distance de confort
inspector-behavior-amplitude = Amplitude
inspector-behavior-period = Période
inspector-double-click-reset-hint = Double-cliquez pour rétablir la valeur par défaut.
inspector-opacity = Opacité
inspector-fps = FPS
inspector-playing = Lecture
inspector-x = X
inspector-y = Y
inspector-z-index = z-index
inspector-nothing-selected-headline = Rien de sélectionné
inspector-nothing-selected-hint = Cliquez sur un personnage dans l'onglet Scène, ou appuyez sur N pour les parcourir.

behavior-idle = Au repos
behavior-walk = Se promener
behavior-follow = Suivre le curseur
behavior-follow-edit-mode-only = Ce bureau n’indique la position du pointeur à l’application qu’en mode édition : en dehors, le personnage va là où le pointeur était en dernier.
behavior-follow-character = Suivre un personnage
behavior-play-tag = Jouer à chat
behavior-wander = Errance bornée
behavior-bounce = Rebond
behavior-bounce-axis = Axe
behavior-bounce-horizontal = Horizontal
behavior-bounce-vertical = Vertical
behavior-bounce-both = Les deux (cercle)
behavior-script = Script
behavior-script-path-label = Chemin
behavior-script-path-hint = Relatif à votre bibliothèque de ressources — { $path }
behavior-script-params = Paramètres
behavior-script-param-name = nom
behavior-script-add-param = Ajouter
behavior-script-remove-param = Supprimer ce paramètre
script-failed-toast = Le script de comportement { $script } a échoué : { $error }
sound-failed-toast = Impossible de lire le son { $sound } : { $error }

scene-empty-headline = Scène vide
scene-empty-hint = Déposez un PNG / GIF / WebP / MP4 sur l'overlay — ou essayez un preset ci-dessous.
scene-drop-hint = Déposez un PNG / GIF / WebP sur l'overlay pour ajouter un personnage.
scene-character-hidden = { $name } (masqué)
# "Add file…" (1.4): machine-translated, pending native review.
scene-add-file = Ajouter un fichier…
scene-add-file-tooltip = Choisissez des images ou des vidéos à ajouter comme personnages.
scene-paste = Coller
scene-paste-tooltip = Ajoute les personnages copiés à cette scène. Copiés : { $count }
scene-paste-empty = Collez une image ou des fichiers copiés ailleurs — ou des personnages : sélectionnez-les et appuyez sur Ctrl+C, ou faites un clic droit dessus et choisissez Copier, dans cette scène ou une autre.
file-chooser-title = Ajouter des personnages
file-chooser-filter = Images et vidéos
share-chooser-title = Partager une scène
gif-chooser-title = Enregistrer un GIF
character-chooser-title = Partager un personnage
backup-chooser-title = Sauvegarder animaEngine
restore-chooser-title = Restaurer une sauvegarde
restore-chooser-filter = Sauvegardes animaEngine
import-chooser-title = Importer une scène
import-chooser-filter = Scènes et personnages animaEngine
file-chooser-unavailable-toast = Impossible d'ouvrir le sélecteur de fichiers. Il nécessite xdg-desktop-portal.
scene-presets-header = Presets
scene-groups-header = Groupes
scene-characters-header = Personnages
scene-together-header = Ensemble
scene-preset-append = Ajouter
scene-preset-replace = Remplacer
scene-preset-replace-tooltip = Efface la scène actuelle avant d'ajouter

monitor-section-header = Écrans
monitor-mode-label = Répartition
monitor-mode-per-monitor = Un par écran
monitor-mode-span = Étendre sur tous les écrans
monitor-mode-span-unsupported = Sur ce backend, un seul overlay ne peut pas couvrir plusieurs écrans — utilisez « par écran ».
monitor-mode-single = Un seul écran
scene-window-awareness = Atterrir sur les fenêtres (X11)
scene-window-awareness-tooltip = Les personnages avec physique active atterrissent et marchent sur le bord supérieur de vos fenêtres ouvertes. Sessions X11 uniquement — Wayland n’expose pas la position des fenêtres, donc cela n’a aucun effet là-bas.
scene-window-awareness-unavailable = Indisponible sur Wayland natif — aucun protocole n'expose la position des fenêtres.
monitor-pin-label = Épingler à l'écran
monitor-pin-auto = Auto (suit la position)
monitor-pinned-toast = Personnage épinglé à { $name }
monitor-pin-cleared-toast = Le personnage suit maintenant sa position
monitor-no-monitors-detected = Aucun écran détecté

appearance-theme-header = Thème
appearance-theme-label = Thème
appearance-language-header = Langue
appearance-language-no-font = Aucune police n'est installée pour cette écriture — installez d'abord un paquet Noto CJK.
theme-dark = Sombre
theme-light = Clair
theme-dark-hc = Sombre · Contraste élevé
theme-light-hc = Clair · Contraste élevé

onboarding-tabs = Les réglages tiennent en cinq onglets — Inspecteur, Scène, Bibliothèque, Apparence, Raccourcis.
onboarding-quick-toggles = Astuce : V bascule la visibilité, G la gravité — sans ouvrir ce panneau.
onboarding-theme = Les thèmes s'appliquent instantanément — pas de redémarrage.
onboarding-coach-step1 = Bienvenue ! Vos personnages vivent sur le bureau. Cliquez sur le bouton engrenage en haut à droite pour entrer en mode édition.
onboarding-coach-step1-hidden-button = Bienvenue ! Vos personnages vivent sur le bureau. Appuyez sur { $edit } pour entrer en mode édition, ou passez par la zone de notification, ou relancez animaEngine depuis vos applications.
onboarding-coach-step2 = Déposez un PNG, GIF, WebP ou MP4 n’importe où sur l’écran pour l’ajouter comme personnage. Le panneau latéral édite tout ce que vous sélectionnez.
onboarding-coach-step3 = { $palette } ouvre la palette de commandes. { $edit } bascule le mode édition de partout, { $hide } masque l’overlay.
onboarding-coach-next = Suivant
onboarding-coach-skip = Passer la visite
onboarding-coach-done = Compris
first-run-title = Bienvenue dans animaEngine
first-run-intro = Choisissez qui vit sur votre bureau. Vous pourrez tout changer plus tard dans les réglages.
first-run-characters = Personnages
first-run-characters-hint = Cliquez sur l’un d’eux pour le mettre sur le bureau ou l’en retirer.
first-run-preset = Ou partir d’une scène
first-run-preset-pick = Choisir une scène
first-run-continue = Continuer
palette-replace-row = Remplacer la scène par : { $preset }
palette-append-row = Ajouter le preset : { $preset }
palette-footer-hint = Échap ferme · Ctrl+K bascule · ↑↓ + Entrée choisit
onboarding-dismiss = Fermer

menu-duplicate = Dupliquer
menu-copy = Copier
menu-save-gif = Enregistrer en GIF…
menu-share-character = Partager le personnage…
menu-cut = Couper
menu-reset-transform = Réinitialiser la transformation
menu-toggle-gravity = Basculer la gravité
menu-bring-forward = Mettre au premier plan
menu-send-backward = Renvoyer à l'arrière
menu-delete = Supprimer

toggle-enter-edit = Entrer en mode édition
toggle-exit-edit = Quitter le mode édition

# Palette placeholder (1.4): machine-translated, pending native review.
palette-search-placeholder = Rechercher des actions, thèmes et presets…
palette-switch-theme = Passer au thème { $theme }

settings-tab-library = Bibliothèque

# Asset library tab
library-empty-headline = Aucun asset indexé
library-empty-hint = Déposez des fichiers dans { $path } ou définissez ANIMA_ASSETS_DIR.
library-no-asset-root = Aucun dossier d'assets trouvé. Créez-en un dans { $path }
library-search-placeholder = Rechercher des assets…
library-no-match = Aucun résultat pour cette recherche
library-add-to-scene = Ajouter à la scène
library-builtin-header = Personnages inclus
library-builtin-hint = Dessinés par l’application elle-même. Cliquez sur l’un d’eux pour l’ajouter à la scène.
library-kind-image = Image
library-kind-animated = Animé
library-kind-video = Vidéo
library-asset-added-toast = { $name } ajouté à la scène
library-count = { $n ->
        [one] { $n } asset indexé
       *[other] { $n } assets indexés
    }

# ── Keybindings tab (D.1) — placeholder pending D.4 native-speaker audit
settings-tab-keybindings = Raccourcis
keybindings-unbound = (non assigné)
keybindings-add = Ajouter
keybindings-recording = Appuyez sur une combinaison… (Échap pour annuler)
keybindings-conflict = En conflit avec { $action }
keybindings-reset-all = Tout réinitialiser aux valeurs par défaut
keybindings-reset-one = Réinitialiser par défaut
keybindings-remove-chord = Supprimer ce raccourci
keybindings-help = Les raccourcis personnalisés sont conservés dans config.toml
# Modifier names as this language's keyboards print them. Display only:
# config.toml always stores the English names. Kept in English unless
# the convention is certain; see R39 in docs/runtime-findings.md.
key-mod-ctrl = Ctrl
key-mod-shift = Shift
key-mod-alt = Alt
key-mod-super = Super
key-escape = Échap
key-space = Espace
key-tab = Tab
key-enter = Entrée
key-backspace = Retour arr.
key-delete = Suppr
key-home = Début
key-end = Fin
key-page-up = Pg préc.
key-page-down = Pg suiv.

# ── Action labels (D.1.7) — placeholder pending D.4 native-speaker audit
action-toggle-edit-mode = Basculer le mode édition
action-hide-overlay = Masquer / afficher l’overlay
action-pause-all = Mettre toutes les animations en pause
action-toggle-focus = Lancer ou arrêter le minuteur
action-toggle-snooze = Mettre en veille 15 minutes ou réveiller
action-toggle-mute = Couper ou rétablir les sons
action-quit-with-save = Quitter (enregistrer la configuration)
action-save-now = Enregistrer la configuration maintenant
action-open-command-palette = Palette de commandes
# Undo (1.5): machine-translated, pending native review.
action-undo = Annuler
action-redo = Rétablir

# Groups (1.5): machine-translated, pending native review.
action-group-selected = Grouper la sélection
action-ungroup-selected = Dissocier la sélection
menu-group = Grouper
menu-ungroup = Dissocier
group-default-name = Groupe { $number }
group-copy-name = { $name } (copie)
toast-grouped = Groupés sous { $name }
toast-ungrouped = Groupes dissous : { $count }
toast-nothing-to-ungroup = Rien de la sélection n’est dans un groupe
scene-groups-empty-hint = Sélectionnez plusieurs personnages et appuyez sur Ctrl+G — ou faites un clic droit dessus et choisissez Grouper.
scene-group-members = Personnages : { $count }
scene-group-select-tooltip = Sélectionner les personnages de ce groupe
scene-group-rename = Renommer le groupe
scene-group-show = Afficher le groupe
scene-group-hide = Masquer le groupe
scene-group-ungroup = Dissocier — les personnages restent

# Arrange and snap (1.5): machine-translated, pending native review.
arrange-align-left = Aligner les bords gauches
arrange-align-center = Centrer sur une ligne verticale
arrange-align-right = Aligner les bords droits
arrange-align-top = Aligner les bords supérieurs
arrange-align-middle = Centrer sur une ligne horizontale
arrange-align-bottom = Aligner les bords inférieurs
arrange-distribute-horizontally = Répartir également en largeur
arrange-distribute-vertically = Répartir également en hauteur
scene-snap = Magnétisme pendant le glissement
scene-snap-tooltip = Les bords et les centres s’aimantent à ceux des écrans et des autres personnages. Maintenez Alt en glissant pour placer librement.
scene-bump = Les personnages se heurtent
scene-bump-tooltip = Avec la gravité (G), les personnages atterrissent sur la tête des autres ; ceux qui marchent font demi-tour en se croisant.
scene-greet = Les personnages se saluent quand ils se croisent
scene-greet-tooltip = Deux qui se rejoignent — en marchant, en se suivant, en atterrissant l’un sur l’autre — s’arrêtent un instant et se saluent, avec un cœur. Pas trop souvent.
greet-hi = Salut !
greet-hello = Bonjour !
greet-hey = Coucou !

action-cycle-entity = Passer au personnage suivant
action-select-all = Sélectionner tous les personnages
action-open-context-menu = Ouvrir le menu de la sélection
action-delete-selected = Supprimer le personnage sélectionné
action-nudge-up = Déplacer la sélection vers le haut
action-nudge-down = Déplacer la sélection vers le bas
action-nudge-left = Déplacer la sélection vers la gauche
action-nudge-right = Déplacer la sélection vers la droite
action-center-on-screen = Centrer la sélection à l’écran
action-toggle-visible = Basculer la visibilité
action-toggle-gravity = Basculer la gravité
action-toggle-playback = Basculer lecture/pause
action-duplicate-selected = Dupliquer la sélection
action-copy-selected = Copier la sélection
action-cut-selected = Couper la sélection
action-paste = Coller
action-reset-transform = Réinitialiser échelle / opacité
action-bring-forward = Avancer la sélection
action-send-backward = Reculer la sélection
action-fps-up = Augmenter les FPS
action-fps-down = Diminuer les FPS
action-opacity-up = Augmenter l’opacité
action-opacity-down = Diminuer l’opacité
action-cycle-monitor = Changer l’épinglage d’écran
action-show-entity-info = Afficher les infos du personnage
action-show-help = Afficher l’aide clavier

# ── Accessibility section (D.3) — placeholder pending D.4 native-speaker audit
appearance-accessibility-header = Accessibilité
appearance-accesskit-label = Prise en charge des lecteurs d’écran
# Screen readers (1.4): machine-translated, pending native review.
appearance-accesskit-hint = Permet aux lecteurs d’écran (Orca et d’autres, via AT-SPI) de lire et d’utiliser les panneaux. Désactivé, un lecteur d’écran voit une fenêtre vide. Remarque : tant qu’un lecteur tourne, le texte saisi dans les panneaux passe sur le bus AT-SPI, où tout processus de votre utilisateur peut le lire.
# Machine-translated, pending native review.
appearance-accesskit-unsupported = Les lecteurs d’écran ne sont pas encore pris en charge sur ce système.
appearance-reduced-motion-label = Réduire les animations
appearance-reduced-motion-hint = Ignore les transitions de l’interface (glissement du panneau, fondus, apparition de la palette) et arrête le balancement décoratif. Les animations qui portent un état restent actives.
appearance-reduced-motion-desktop = Activé, car votre bureau demande moins d’animations.
appearance-large-bubbles-label = Texte agrandi dans les bulles
appearance-large-bubbles-hint = Le texte de toutes les bulles est plus grand, pour le lire de loin ou avec une vue basse.
appearance-hover-startle-label = Sursaut au survol
appearance-hover-startle-hint = Les mascottes reculent devant le pointeur quand il s'approche. Le suivi du curseur est réservé à X11, donc sous Wayland natif cela ne réagit qu'en mode édition.
# Full-screen apps (1.5): machine-translated, pending native review.
appearance-fullscreen-label = Quand une app est en plein écran
appearance-fullscreen-hint = Jeux, vidéos et présentations qui remplissent l’écran. Fonctionne sous X11 et sur les compositeurs Wayland comme sway et Hyprland ; sous GNOME et KDE avec Wayland, seulement pour les apps qui passent par XWayland.
appearance-apps-label = Masquer aussi pour ces applis
appearance-apps-hint = Tant que l’une d’elles est la fenêtre au premier plan — un appel vidéo, un stream, un jeu —, les personnages se masquent, comme pour une appli en plein écran. X11 et compositeurs Wayland comme sway et Hyprland ; sous GNOME et KDE avec Wayland, seulement les applis qui passent par XWayland.
appearance-apps-remove = Retirer { $app }
appearance-apps-add = Ajouter une appli ouverte…
appearance-apps-none-open = Aucune appli que cette session peut voir n’est ouverte.
appearance-behind-windows-label = Derrière vos fenêtres
appearance-behind-windows-hint = Les personnages vivent sur le bureau, sous vos fenêtres, plutôt que par-dessus. Le mode édition les ramène devant ; si le bouton ⚙ est caché, { $edit } ou la zone de notification l’ouvre.
appearance-tap-label = On peut toucher les personnages
appearance-tap-hint = Hors du mode édition aussi : une touche sur un personnage le pousse — un saut et une phrase à lui. Les clics partout ailleurs atteignent toujours vos fenêtres, et l’appli où vous tapez garde le clavier.
appearance-toggle-button-label = Afficher le bouton ⚙
appearance-toggle-button-hint = Le bouton en haut à droite qui ouvre le mode édition. Masqué, il ne reçoit aucun clic : le mode édition s’ouvre alors avec { $edit }, depuis la zone de notification ou en relançant animaEngine depuis vos applications.
appearance-effects-label = Petits effets
appearance-effects-hint = Des cœurs quand on touche un personnage, un nuage de poussière là où l'un atterrit lourdement, et des z quand ils s'endorment. Aucun avec Réduire les animations.
appearance-bedtime-label = Heure du coucher
appearance-bedtime-hint = Les personnages s’assoupissent entre ces heures, quel que soit l’utilisateur au clavier ; le mode édition les réveille le temps qu’il dure. La nuit compte comme une pause pour les rappels.
appearance-moods-label = Humeur selon l’heure
appearance-moods-hint = Plus vifs le matin, plus lents le soir — la marche et l’animation suivent l’horloge — et, avec l’heure du coucher, un bâillement dans la demi-heure qui précède.
appearance-sounds-mute = Couper les sons
appearance-sounds-hint = Touchers, rappels, minuteur de concentration et scripts. Coupés, on n’entend rien et le périphérique audio reste fermé.
appearance-sounds-volume = Volume
appearance-sounds-bedtime = Silence à l’heure du coucher
appearance-sounds-bedtime-hint = Aucun son pendant que les personnages dorment à l’heure du coucher.
mood-yawn = *bâille*
appearance-bedtime-from = de
appearance-bedtime-to = à
fullscreen-hide = Masquer les personnages
fullscreen-pause = Les mettre en pause
fullscreen-ignore = Les laisser continuer
# Pausing when away (1.5): machine-translated, pending native review.
appearance-away-label = Pause quand je suis absent
appearance-away-hint = Sans souris ni clavier pendant ce temps, les personnages s’arrêtent, atterrissent et s’assoupissent ; votre prochaine action les réveille.
away-never = Jamais
away-after-minutes = Après { $minutes } min
appearance-away-unavailable = Cette session ne peut pas savoir quand vous êtes absent : il faut GNOME, un vrai serveur X ou un compositeur Wayland avec notifications d’inactivité.
appearance-battery-label = Pause sur batterie
appearance-battery-hint = Les personnages s’immobilisent tant que l’ordinateur fonctionne sur batterie.
appearance-frame-rate-label = Images par seconde en mouvement
appearance-frame-rate-hint = Un personnage qui marche, rebondit ou en suit un autre redessine tout l’overlay à chaque image. À 30 par seconde, la carte graphique a deux fois moins de travail, et ils vont aussi vite. Le mode édition dessine toujours à 60.
frame-rate-smooth = 60, le plus fluide
frame-rate-light = 30, plus léger
frame-rate-light-on-battery = 30 sur batterie, sinon 60
appearance-welcome-label = Me saluer à mon retour
appearance-welcome-hint = Après un moment loin de l’ordinateur, un personnage vous salue à votre retour — « Bonjour ! » après la nuit. Pas à l’heure du coucher.
appearance-backup = Sauvegarder…
appearance-backup-hint = Tout dans un seul fichier — réglages, scènes enregistrées, leurs images — à garder, ou à emporter sur un autre ordinateur.
appearance-restore = Restaurer…
appearance-restore-hint = Récupérer une sauvegarde : ses scènes s’ajoutent aux vôtres et ses réglages remplacent ceux-ci (les anciens restent dans config.toml.before-restore).
welcome-back = Bon retour !
welcome-morning = Bonjour !
# Start at login (1.5): machine-translated, pending native review.
appearance-autostart-label = Lancer à la connexion
appearance-autostart-hint = Lancer animaEngine quand vous ouvrez votre session.
appearance-autostart-reason = Pour lancer animaEngine à l’ouverture de session.
appearance-autostart-failed = Impossible de le changer : { $error }
# Named scenes (1.5): machine-translated, pending native review.
scene-scenes-header = Scènes
scene-scenes-hint = Enregistrez ce qui est à l’écran sous un nom, et revenez-y ici, depuis la palette de commandes ou avec « Scène suivante » dans la zone de notification.
scene-scene-name-hint = Nom de la scène
scene-scene-save-new = Enregistrer comme scène
scene-scene-load-tooltip = Passer à cette scène — Annuler revient en arrière
scene-scene-save-over = Enregistrer ce qui est à l’écran sous { $name }
scene-scene-share = Partager { $name } en un seul fichier, images comprises
scene-import = Importer…
scene-import-tooltip = Ouvrez une scène qu’on vous a partagée (un fichier .animascene). Déposer le fichier sur l’overlay marche aussi.
scene-scene-delete = Supprimer la scène
scene-scene-delete-confirm = Supprimer ?
scene-scene-delete-cancel = Garder
scene-scene-save-failed = Non enregistrée : { $error }
scene-scene-delete-failed = Non supprimée : { $error }
toast-scene-loaded = Scène : { $name }
toast-scene-partly-read = Certains personnages n’ont pas pu être lus — créés par une version plus récente, ou mal saisis — et ont été laissés de côté.
toast-scene-failed = Scène non chargée : { $error }
toast-scene-shared = Scène prête à partager : { $path }
toast-scene-shared-scripts = Les scripts de comportement ne sont pas partagés ; personnages immobiles dans le fichier : { $count }
toast-scene-share-failed = Échec du partage : { $error }
toast-gif-saved = GIF enregistré : { $path }
toast-gif-failed = Impossible d’enregistrer le GIF : { $error }
toast-character-shared = Personnage prêt à partager : { $path }
toast-character-shared-script = Son script de comportement n’est pas partagé : dans le fichier, il reste immobile.
toast-character-added = { $name } ajouté
toast-characters-added = Personnages ajoutés : { $count }
toast-backup-saved = Sauvegardé : { $path }
toast-backup-failed = Échec de la sauvegarde ou de la restauration : { $error }
toast-restored = Restauré : les réglages, et scènes ajoutées : { $count }
toast-scene-imported = Scène importée : { $name }
toast-scene-import-failed = Échec de l’import : { $error }
toast-no-scenes = Aucune scène enregistrée pour l’instant — enregistrez-en une dans l’onglet Scène.
palette-load-scene = Passer à la scène : { $name }
palette-snooze-minutes = Mettre en veille { $minutes } minutes
palette-focus-start = Lancer le minuteur de concentration
palette-focus-stop = Arrêter le minuteur de concentration
palette-snooze-morning = Mettre en veille jusqu’au matin
tray-next-scene = Scène suivante
tray-show-overlay = Afficher l’overlay
tray-hide-overlay = Masquer l’overlay
tray-snoozing-until = En veille jusqu’à { $until }
tray-wake = Réveiller maintenant
tray-quit = Quitter
palette-mute = Couper les sons
palette-unmute = Rétablir les sons
# Reminders (1.5): machine-translated, pending native review.
scene-reminders-header = Rappels
scene-reminders-hint = Un personnage le dit de temps en temps, dans une bulle. Le temps passé loin de l’ordinateur compte comme une pause et le remet à zéro.
scene-focus-header = Minuteur de concentration
scene-focus-hint = Travaillez un moment, puis un personnage vous dit qu’il est temps de faire une pause — et quand reprendre. Pendant ce temps, les rappels attendent. Aussi depuis la palette de commandes ou avec « Lancer le minuteur de concentration » dans la zone de notification.
scene-focus-work = Travail
scene-focus-break = Pause
scene-focus-start = Lancer
scene-focus-stop = Arrêter
scene-focus-working = Concentration jusqu’à { $until }
scene-focus-on-break = En pause jusqu’à { $until }
reminder-sound-label = Son des rappels et du minuteur de concentration
reminder-sound-none = Aucun
reminder-sound-speaker = Le son au toucher du personnage qui parle
reminder-notify-label = Aussi en notifications du bureau
reminder-notify-hint = Les rappels et le minuteur arrivent aussi dans les notifications du bureau — tout de suite quand les personnages ne sont pas visibles, au lieu de les attendre.
focus-said-started = Place à la concentration — jusqu’à { $until }.
focus-said-break = C’est la pause ! Reprise à { $until }.
focus-said-back = Fin de la pause — on s’y remet jusqu’à { $until }.
scene-reminder-every = toutes les { $minutes } min
scene-reminder-anyone = n’importe quel personnage
scene-reminder-delete = Supprimer le rappel
scene-reminder-text-hint = Ce qu’il faut dire
scene-reminder-minutes = Toutes les (minutes)
scene-reminder-timed = À une heure précise
scene-reminder-at = à
scene-reminder-on-date = à une date
scene-reminder-days = Jours
scene-reminder-date = Date
scene-reminder-who = Qui le dit
scene-reminder-add = Ajouter un rappel
reminder-break = C’est l’heure d’une petite pause !
reminder-water = Buvez un verre d’eau.
reminder-stretch = Levez-vous et étirez-vous.
# Scenes by time of day (1.5): machine-translated, pending native review.
scene-schedule-header = Changer automatiquement
scene-schedule-hint = Passer à une scène enregistrée à heures fixes — Travail à 09:00 en semaine, par exemple. Pas pendant que vous modifiez : il attend alors.
scene-schedule-needs-scene = Enregistrez une scène ci-dessus pour y passer selon un horaire.
scene-schedule-row = { $time } · { $days } → { $scene }
scene-schedule-every-day = tous les jours
scene-schedule-weekdays = en semaine
scene-schedule-weekends = le week-end
scene-schedule-at = À
scene-schedule-minute = Minute
scene-schedule-days = Jours
scene-schedule-scene = Scène
scene-schedule-add = Ajouter
scene-schedule-delete = Supprimer la règle

# ── Warning banners (D.5) — placeholder pending native-speaker audit
warning-global-hotkeys-unavailable = Les raccourcis globaux n’ont pas pu être enregistrés (typique d’une session Wayland native). Le menu de la zone de notification et le bouton ⚙ fonctionnent toujours.
warning-hot-reload-disconnected = Le processus de rechargement à chaud s’est arrêté de façon inattendue ; les modifications de configuration en cours ne s’appliqueront qu’après un redémarrage.
# Machine-translated, pending native review.
warning-config-unreadable = Votre fichier de configuration n'a pas pu être lu ; la scène par défaut a été chargée. L'original est conservé à côté sous le nom config.toml.bak-corrupt.
warning-config-partly-unread = Une partie de votre fichier de configuration n'a pas pu être lue : elle vient peut-être d'une version plus récente d'animaEngine, ou contient une faute de frappe. L'application continue sans elle : ses personnages sont masqués et ses réglages gardent leur valeur par défaut, mais tout est conservé dans le fichier.
action-toggle-perf-overlay = Basculer l’overlay de performance

# ── What's new (D.7) — placeholder pending native-speaker audit
# 1.4 highlights: machine-translated, pending native review.
whats-new-header = Nouveautés de la 1.5
whats-new-alive = Les personnages prennent vie : touchez-les, et laissez-les se saluer, jouer à chat ou se suivre.
whats-new-your-day = Des rappels à heure précise, un minuteur de concentration, l’heure du coucher et la mise en veille — et un salut à votre retour.
whats-new-editing = Annulez avec Ctrl+Z, sélectionnez plusieurs personnages à la fois, groupez-les et alignez-les.
whats-new-files = Les scènes ont un nom, une image et un horaire ; partagez une scène ou un seul personnage, ou sauvegardez tout dans un seul fichier.
whats-new-sound = Des sons au volume voulu, avec un volume propre à chaque personnage, le silence à l’heure du coucher, et la sourdine depuis la zone de notification ou un raccourci.
whats-new-keyboard = Tout aussi au clavier : Shift+F10 ouvre le menu d’un personnage, Ctrl+A les sélectionne tous, N passe de l’un à l’autre.
onboarding-keybindings = Cliquez sur un raccourci pour le retirer, ou sur Ajouter puis les touches pour en enregistrer un nouveau.
onboarding-perf-overlay = Appuyez sur Ctrl+Shift+` pour ouvrir l’overlay de performance en direct.
appearance-reset-onboarding = Réinitialiser les astuces de démarrage

scene-empty-action-browse-presets = Parcourir les presets
library-empty-action-copy-path = Copier le chemin dans le presse-papiers

appearance-reset-onboarding-hint = Fait revenir les astuces masquées et le panneau « Nouveautés ».
appearance-about-header = À propos
about-version = animaEngine { $version }
about-licence = Logiciel libre, sous licence MIT.
about-privacy = Aucune connexion réseau : rien de ce que vous faites ici ne quitte cet ordinateur.
about-components = Construit avec { $count } composants open source, chacun sous sa propre licence.
about-licences-button = Licences…
about-licences-title = Licences
about-report-button = Copier le rapport de diagnostic
about-report-hint = La version, le système, la carte graphique et les derniers avertissements, sans les chemins de vos fichiers. Rien n’est envoyé : collez-le là où vous demandez de l’aide.
about-report-copied = Copié — collez-le dans votre rapport de bug.

# ── Portal shortcuts (T.3) ────────────────────────────────────────────
portal-denied-x11-fallback-toast = Permission de raccourcis refusée — les raccourcis X11 prennent le relais. Réessayez depuis l’onglet Raccourcis.
portal-denied-native-toast = Permission de raccourcis refusée — le menu de la zone de notification et les raccourcis du compositeur fonctionnent toujours.

# ── Keybindings backend status (T.4) ─────────────────────────────────
keybindings-backend-label = Raccourcis globaux via :
keybindings-backend-tooltip = Quel mécanisme délivre les trois raccourcis globaux (édition, masquage, pause) quand d’autres applications ont le focus. Résolu au démarrage ; les raccourcis internes ne sont pas concernés.
keybindings-backend-portal-waiting = Le bureau (en attente de votre accord)
keybindings-backend-portal = Le bureau
keybindings-backend-grab = L’app elle-même
keybindings-backend-grab-declined = L’app elle-même (permission de raccourcis refusée)
keybindings-backend-compositor = Aucun — associez des touches dans votre compositeur, ou utilisez le menu de la zone de notification
keybindings-backend-tray = Aucun — utilisez le menu de la zone de notification
keybindings-portal-restart-hint = Les changements de déclencheurs s’appliquent au prochain lancement (le bureau retient votre accord).
keybindings-restart-hint = Les changements de déclencheurs s’appliquent au prochain lancement.

# ── Monitor hotplug (T.9) ─────────────────────────────────────────────
monitor-unplugged-toast = { $n ->
        [0] Écran { $name } déconnecté.
        [one] Écran { $name } déconnecté — { $n } personnage épinglé suit désormais sa position.
       *[other] Écran { $name } déconnecté — { $n } personnages épinglés suivent désormais leur position.
    }
monitor-plugged-toast = Écran { $name } connecté.

# ── Shimeji import (U.4) ──────────────────────────────────────────────
library-import-shimeji-header = Importer un pack Shimeji
library-import-shimeji-hint = Déposez le dossier du pack sur l’overlay ou collez son chemin ici. Les sprites sont copiés dans la bibliothèque.
library-import-shimeji-button = Importer
shimeji-imported-toast = { $n ->
        [0] { $name } importé
        [one] { $name } importé ({ $n } élément ignoré — voir le journal)
       *[other] { $name } importé ({ $n } éléments ignorés — voir le journal)
    }
shimeji-import-failed-toast = Échec de l’import : { $reason }
shimeji-no-library-toast = Aucun dossier de bibliothèque — créez d’abord { $path }.
crash-report-found-toast = La session précédente a planté. Un rapport a été enregistré dans { $path } — joignez-le à un ticket GitHub.
fatal-start-graphics = animaEngine n’a pas pu démarrer : le dessin a échoué sur cet ordinateur. Il lui faut DirectX 12, Vulkan ou OpenGL du pilote graphique ; mettre à jour le pilote peut aider.
fatal-start-desktop = animaEngine n’a pas pu démarrer : il n’a pas pu ouvrir sa fenêtre.
fatal-stopped-graphics = animaEngine s’est arrêté : le dessin a échoué sur cet ordinateur et n’a pas pu reprendre. Mettre à jour le pilote graphique peut aider.
fatal-stopped = animaEngine s’est arrêté à cause d’une erreur.
fatal-crash-report = Un rapport a été enregistré dans { $path } — joignez-le à un ticket GitHub.
fatal-log = Les détails sont dans le journal : { $path }

# ── Group composition hint (C.9) ──────────────────────────────────────
inspector-group-hint = Composé par le groupe { $group } : { $transform }
# Multiple selection (1.5): machine-translated, pending native review.
inspector-multi-selected = { $count } sélectionnés. Ce panneau modifie { $name } ; le glisser, les raccourcis et le menu du clic droit agissent sur tous.

# ── App-layer toasts (V.6 — F1 closure) ──────────────────────────────
toast-config-saved = Configuration enregistrée
# Hot-reload toasts: machine-translated, pending native review.
toast-config-reloaded = Configuration rechargée depuis le disque
toast-config-reload-failed = Configuration non rechargée — le fichier est invalide ou en cours d'écriture. La scène actuelle est conservée.
toast-config-reload-discarded = Configuration non rechargée — vous avez modifié la scène pendant le chargement.
toast-save-failed = Échec de l’enregistrement : { $error }
toast-rejected = Rejeté : { $reason }
toast-added = { $name } ajouté
toast-load-failed = Échec du chargement : { $error }
toast-entity-load-failed = { $name } : { $error }
toast-theme-switched = Thème : { $theme }
toast-preset-entry-failed = Impossible d’ajouter l’entrée du preset : { $error }
toast-preset-loaded = Preset chargé : { $name }
toast-duplicated = { $name } dupliqué
# Multiple selection (1.5): machine-translated, pending native review.
toast-duplicated-many = Personnages dupliqués : { $count }
toast-duplicate-failed = Échec de la duplication : { $error }
toast-deleted = { $name } supprimé
# Multiple selection (1.5): machine-translated, pending native review.
toast-deleted-many = Personnages supprimés : { $count }
toast-copied = { $name } copié
toast-copied-many = Personnages copiés : { $count }
toast-cut = { $name } coupé
toast-cut-many = Personnages coupés : { $count }
toast-pasted = { $name } collé
toast-pasted-many = Personnages collés : { $count }
toast-paste-failed = Échec du collage : { $error }
toast-nothing-to-paste = Rien à coller : copiez d’abord un personnage ou une image
pasted-image-name = Image collée
toast-playback-resumed = Lecture reprise
toast-playback-paused = Lecture en pause
# Undo (1.5): machine-translated, pending native review.
toast-undone = Annulé
toast-redone = Rétabli
toast-nothing-to-undo = Rien à annuler
toast-nothing-to-redo = Rien à rétablir
inspector-wander-box = Zone d’errance
toast-perf-snapshot = Instantané de performance : { $path }
toast-perf-snapshot-failed = Échec de l’instantané : { $error }

# Why a file was not taken, presets, the tray's tooltip, demo names (1.5)
error-file-unreadable = Le fichier n’a pas pu être lu : { $error }
error-not-a-file = Ce n’est pas un fichier.
error-image-unreadable = { $name } ne peut pas être lu comme une image : le fichier est peut-être abîmé, ou pas du type que dit son nom.
error-video-unreadable = { $name } ne peut pas être lu comme une vidéo : le fichier est peut-être abîmé, ou ce n’est pas un MP4 en H.264.
error-folder-no-frames = { $name } ne contient aucune image PNG. Un dossier est ajouté comme une animation, ses fichiers PNG dans l’ordre de leurs noms.
error-file-too-big = Le fichier fait { $size } Mo ; on peut ajouter { $max } Mo au plus.
error-file-type = Les fichiers .{ $ext } ne peuvent pas être affichés ; PNG, JPEG, GIF, WebP et MP4, si.
error-file-no-extension = Le nom du fichier n’a pas d’extension qui dise ce qu’il est ; PNG, JPEG, GIF, WebP et MP4 peuvent être affichés.
error-asset-not-found = Introuvable : { $path }
error-not-a-folder = Ce n’est pas un dossier : { $path }
error-no-frames = Aucune image dans { $path }
error-image-too-large = L’image fait { $width }×{ $height } ; { $max }×{ $max } au plus peuvent être affichés.
error-share-too-big = La scène dépasse { $max } Mo : trop grande pour être partagée en un seul fichier.
error-backup-too-big = L’ensemble dépasse { $max } Mo : trop pour une seule sauvegarde.
error-picture-not-shareable = { $path } n’est pas une image qui peut être partagée.
error-file-over = Le fichier dépasse { $max } Mo.
error-not-a-scene-file = Ce n’est ni une scène ni un personnage d’animaEngine.
error-not-a-backup = Ce n’est pas une sauvegarde d’animaEngine.
error-file-damaged = Le fichier est endommagé, ou n’a pas été créé par animaEngine.
error-file-newer = Il a été créé par une version plus récente d’animaEngine ; mettez animaEngine à jour pour l’ouvrir.
error-too-many-characters = Au plus { $max } personnages à l’écran : supprimez-en pour en ajouter d’autres.
shimeji-no-actions = Le pack n’a pas de actions.xml dans son dossier conf.
shimeji-no-idle = Le pack n’a pas de pose de repos (une action Stay).
shimeji-not-utf8 = Le XML du pack n’est pas en UTF-8 ; les packs en Shift-JIS ne peuvent pas être lus.
shimeji-too-big = Le pack est trop gros : { $sprites } images et { $max } Mio au plus.
tray-tooltip = Clic droit pour les options
preset-cozy-companion = Compagnon douillet
preset-cozy-companion-about = Un fantôme paisible qui erre tranquillement à droite.
preset-productivity-zen = Zen productif
preset-productivity-zen-about = Un slime et un cœur, immobiles, dans un coin tranquille.
preset-halloween-party = Fête d’Halloween
preset-halloween-party-about = Trois fantômes défilent le long du bord inférieur.
preset-birthday-confetti = Confettis d’anniversaire
preset-birthday-confetti-about = Une pluie de cœurs et d’étoiles. Gravité activée.
preset-studio-session = Séance en studio
preset-studio-session-about = Les cinq personnages de démo répartis sur le bureau.
preset-cursor-follower = Suiveur de curseur
preset-cursor-follower-about = Un chat suit votre souris partout.
preset-meadow-friends = Amis du pré
preset-meadow-friends-about = Un lapin, une grenouille, un robot, un nuage et un champignon, chacun à ses affaires.
preset-companion = Compagnon
preset-zen-slime = Slime zen
preset-zen-heart = Cœur zen
preset-ghost-n = Fantôme { $n }
demo-ghost = Fantôme
demo-slime = Slime
demo-heart = Cœur
demo-star = Étoile
demo-cat = Chat
demo-bunny = Lapin
demo-frog = Grenouille
demo-robot = Robot
demo-cloud = Nuage
demo-mushroom = Champignon
demo-name = { $name } (démo)
scene-shared-unnamed = Scène partagée
