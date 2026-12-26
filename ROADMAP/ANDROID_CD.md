# Android / Musicolet et import CD

## Android (adaptateur de dossier monté, expérimental)

La page Gestion des appareils → Android / Musicolet expose indépendamment
les morceaux individuels, listes de lecture (ordre et répétitions préservés),
et le dossier Musique choisi. Les cases incluses/exclues priment
sur la sélection de la bibliothèque entière ou d'une liste. Le catalogue
est lu sans déplacer/copier/modifier la source ; Elisa peut continuer à
utiliser le dossier source, inchangé.

- Choisir un dossier **local existant** (ou monté par Linux sous un vrai
  chemin de fichiers, pas une URI distante). L'adaptateur crée un seul
  répertoire dédié `Wapititune Sync` à l'intérieur, jamais dans le dossier
  de musique source.
- Calculer l'aperçu, qui comporte additions, mises à jour, retraits et
  quantité totale sélectionnée. Les empreintes SHA-256 lient le contenu du
  plan à la confirmation.
- Confirmer uniquement si la liste correspond à ce qu'on veut transférer.
  Les fichiers sont copiés avec vérification des empreintes, plans invalidés
  si la cible ou source change. Un manifeste exclusif décrit le sous-dossier.
  Les fichiers non gérés, liens symboliques, fichiers déplacés ou modifiés
  hors Wapititune ne sont ni adoptés ni supprimés ; l'opération sera bloquée.
- Les fichiers M3U8 générés utilisent uniquement des noms relatifs
  sécurisés ; les références absolues et la traversée de répertoire sont
  exclues. Aucun service en ligne n'est nécessaire.
- L'échange de la génération est atomique avec `renameat2`.
  Une copie de staging exige de l'espace supplémentaire pour la totalité de
  la sélection (même pour une mise à jour). Ne pas débrancher pendant la
  publication ; le disque doit accepter `RENAME_EXCHANGE` lors d'une mise
  à jour. Si ce n'est pas possible, l'adaptateur refuse le remplacement.
  Une interruption peut laisser un dossier caché de récupération, qui n'est
  pas réutilisé silencieusement.
- Pas de conversion de format : l'appareil devra savoir lire le contenu
  d'origine. Pas d'écriture de métadonnées sur les fichiers sources.

**État testé** : tests Rust avec petits MP3/FLAC silencieux synthétiques,
destination temporaire locale. Le matériel Android, l'import réel dans
Musicolet, USB-MTP, l'échange atomique sur un volume FAT/exFAT, la capacité
réelle du téléphone et les interruptions USB restent à valider. Ne pas
présenter ces tests de laboratoire comme une synchronisation Android
physique validée. Le développement de l'adaptateur MTP direct reste à faire.

## CD (adaptateur expérimental en ligne de commande)

Le noyau `cd_rip` comprend la détection sysfs **sans ouverture du lecteur**,
les métadonnées manuelles et le simulateur original de PCM stéréo silencieux
(44,1 kHz, 16 bits, 1–30 s). Le nouveau module `cd_rip_execute` ajoute
l'extraction CDDA explicite via libcdio/paranoia, les plans d'albums et
l'encodage réel. Il ne lance aucune action à l'insertion.

### Dépendances optionnelles

- ABI système `libcdio.so.21`, `libcdio_cdda.so.2` et
  `libcdio_paranoia.so.2` (chargées dynamiquement, aucune dépendance de
  compilation ni installation automatique). Ces ABI sont présentes sur
  Éléonore ; le CLI cdparanoia, lui, n'est pas installé.
- `/usr/bin/ffmpeg` et `/usr/bin/ffprobe` avec les encodeurs MP3
  (libmp3lame), FLAC, ALAC et WAV.
- Un lecteur optique GNU/Linux explicitement sélectionné `/dev/srN`, avec
  l'accès utilisateur nécessaire. Aucun accès à un disque non optique,
  image CD, chemin arbitraire, lien symbolique, montage automatique,
  commande d'éjection, lecture sonore ou gravure. L'adaptateur libcdio
  appelle uniquement les opérations TOC et extraction CDDA ; la bibliothèque
  système gère l'ouverture matérielle. Il refuse les pistes de données,
  les CD à quatre canaux détectés et ceux avec préaccentuation détectée.

### Parcours manuel de validation, après avoir branché un lecteur et choisi
un disque dont l'utilisateur autorise l'extraction

Les commandes sont encore un outil de développement (exemple Cargo), pas
une interface publique stable. **Ne les exécuter sur un vrai lecteur que
si son propriétaire a demandé cet essai.**

1. Détection des lecteurs, sans ouvrir de disque :

   ```sh
   cargo run --example import_cd -- list
   ```

2. Lecture explicite de la TOC du lecteur choisi (adapter `/dev/sr0`).
   Le JSON contient la TOC et des métadonnées initiales modifiables :

   ```sh
   cargo run --example import_cd -- inspect /dev/sr0 > disc.json
   ```

3. Modifier les titres, artistes, album, année et genre dans la partie
   `disc` seule ; ne pas retoucher la TOC ni les durées. Prévisualiser
   l'extraction (sans aucun accès au lecteur ni écriture musicale).
   Le dossier destination doit déjà exister, être canonique et distinct
   de tout album existant. Exemple de sélection des pistes 1 et 2 :

   ```sh
   cargo run --example import_cd -- preview disc.json mp3:320 /chemin/Musique 1,2
   ```

   Les paramètres `mp3:96|128|160|192|224|256|320`, `flac:0…8`, `alac`
   et `wav` sont acceptés. Le plan indique les noms, les tags, le volume
   PCM, le sous-dossier d'album et un jeton de confirmation. Aucune
   écriture si le dossier de l'album existe déjà.

4. Seulement après revue, fournir le jeton du plan exact, les mêmes
   paramètres et le lecteur explicite :

   ```sh
   cargo run --example import_cd -- apply /dev/sr0 disc.json mp3:320 /chemin/Musique 1,2 JETON_DU_PLAN
   ```

   La TOC, le chemin du périphérique et son identité système sont
   revalidés avant extraction, avant chaque piste et avant publication.
   Les secteurs CDDA sont lus avec correction paranoïa et refus en cas
   d'erreur signalée ; la taille PCM est bornée par la TOC. Il n'y a aucun
   enregistrement audio sur les enceintes.

   L'encodeur travaille dans un répertoire temporaire privé. FFprobe
   contrôle le codec, le format stéréo 44,1 kHz et les métadonnées.
   FFmpeg décode ensuite réellement le fichier : les formats sans perte
   doivent correspondre octet pour octet (SHA-256) au PCM extrait, et
   le MP3 doit avoir le nombre attendu de trames à la tolérance
   de deux trames MPEG près. Les tags WAV sont limités par RIFF ;
   les champs titre, artiste et album sont vérifiés, pas tous les champs
   avancés. Aucun remplacement : un seul renommage atomique
   `RENAME_NOREPLACE` publie le nouvel album. Le stockage doit accepter
   cette opération et offrir suffisamment d'espace pour les fichiers
   encodés et le PCM temporaire de la piste en cours (incluant vérification).
   Ctrl+C déclenche l'annulation, sous réserve du retour d'une lecture
   matérielle en cours ; un album incomplet n'est jamais publié. Une
   interruption brutale du processus peut laisser un dossier temporaire
   caché, que l'on ne réutilise ni n'efface automatiquement.

L'album peut ensuite être ajouté à Wapititune par le parcours d'import de
dossier existant. La lecture/écriture de l'ITL, les chemins d'Elisa et les
formats précédents ne sont pas modifiés par l'extracteur.

**État testé** : vrais encodeurs FFmpeg sur **silence original synthétique**
et faux lecteur, y compris décodage et contrôle sans perte, validation
des tags, annulation, TOC modifiée, taille incorrecte, échec encodeur,
collision de dossier et publication atomique. Aucun périphérique physique
n'a été ouvert dans les tests. La résolution des symboles de la bibliothèque
n'est pas une preuve de compatibilité matérielle. Les lecteurs optiques,
disques rayés, décalage de lecture, AccurateRip, CD-Text, MusicBrainz pour
albums CD, les disques à structure inhabituelle et la synchronisation
Apple restent à tester/implémenter selon le cas. Une TOC n'est pas une
empreinte du contenu : deux disques aux bornes identiques restent
indiscernables avant lecture ; ne pas changer de disque pendant l'import.

### Interface Qt

Le menu **Fichier → Importer un CD audio…** ouvre le même parcours dans
la section Gestion des appareils. Rien n'accède au lecteur à l'ouverture
de la page. Cliquer Détecter les lecteurs (sysfs), sélectionner un lecteur,
puis Lire les pistes pour autoriser la consultation explicite de la TOC.
Les titres/artistes de chaque piste, album, artiste d'album, année et genre
sont modifiables ; on peut appliquer le nom d'artiste aux pistes d'un clic.
Cocher les pistes, choisir MP3/FLAC/ALAC/WAV et le dossier, calculer l'aperçu,
puis confirmer. La progression et l'annulation ne bloquent pas le fil
d'interface. Une fois l'album réellement publié, le bouton Ajouter l'album
à la bibliothèque ouvre le dialogue normal d'ajout réversible de Wapititune,
sans toucher les fichiers ni la bibliothèque automatiquement.

**État UI** : composant et contrôleur Qt ajoutés ; syntaxe QML validée.
La compilation intégrée et les essais visuels doivent encore être exécutés.
Aucun test d'interface ne doit lire un lecteur réel avant autorisation
matérielle du propriétaire.
