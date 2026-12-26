# Wapititune — première séance avec mon père
## Objectif de la séance
Remplacer progressivement les besoins d'iTunes Legacy, **pas** remplacer la VM
dès le premier soir. Faire apparaître sa bibliothèque et ses listes fidèlement
dans Wapititune; expérimenter sans toucher aux originaux ni aux appareils.

### 1. Préparer la sécurité (avant de brancher un appareil)

- [ ] Mon père est d'accord avec la séance et contrôle l'accès à son ordinateur.
  Aucun mot de passe, code Apple ou code de confirmation communiqué.
- [ ] Sa VM Windows/iTunes continue de fonctionner normalement. Ne pas désinstaller
  iTunes, supprimer la VM, modifier ses paramètres de stockage ou mettre iOS à jour.
- [ ] Sauvegarde vérifiée de la VM **et** copie indépendante de la bibliothèque
  iTunes et des fichiers musicaux associés (pas seulement le fichier ITL).
  Vérifier qu'un échantillon de la sauvegarde est lisible.
- [ ] Débrancher iPad/iPod pendant la copie de bibliothèque. Vérifier avec lui
  l'état de la synchronisation automatique existante, sans modifier ses réglages
  sans lui. Ne jamais choisir **Effacer et synchroniser / Remove and Sync**.
- [ ] Une sauvegarde iPhone/iPad ordinaire ne remplace pas une sauvegarde des MP3/CD
  synchronisés depuis l'ordinateur :
  https://support.apple.com/en-gb/108771

### 2. Sauvegarder et exporter l'ancienne bibliothèque (dans la VM existante)

- [ ] Copier le dossier bibliothèque iTunes, dont `iTunes Library.itl`, les
  éventuels fichiers `.itdb`, dossier Album Artwork et bibliothèques précédentes.
  Préserver les fichiers médias à leur emplacement réel; la bibliothèque peut
  pointer vers d'autres disques ou dossiers.
- [ ] Depuis iTunes : **Fichier → Bibliothèque → Exporter la bibliothèque…**
  (XML). Conserver l'ITL et l'XML exportés au même moment, nommés et datés.
- [ ] Pour une liste créée sur l'iPad qui apparaît dans iTunes, exporter cette
  liste également en XML si l'option existe dans l'environnement connu, sans
  synchroniser ni transférer de contenu. Garder les exportations séparées.
  https://support.apple.com/en-euro/guide/itunes/itns2998/windows
- [ ] Fermer iTunes et arrêter normalement la VM après export. Ne pas monter un
  même disque brut en lecture-écriture dans les deux systèmes; utiliser seulement
  les chemins déjà accessibles, stables et vérifiés. Faire au moins une copie de
  travail indépendante. Noter tailles, dates,
  sommes SHA-256 et emplacement de sauvegarde. L'original depuis 2008 n'est
  jamais notre fichier de travail.

### 3. Première ouverture Linux (sans appareil)

- [ ] Identifier sa distribution/version et son environnement Qt. Le paquet
  privé a été vérifié sur Éléonore (Qt 6.12.1, x86_64, GLIBC_2.39 nécessaire
  pour ses exécutables; CXXABI_1.3.15 pour Qt). **Pas un binaire multi-distro
  garanti.** Recompiler pour sa distro si nécessaire, pas modifier Linux à
  l'aveugle.
- [ ] Vérifier le paquet extrait dans un nouveau dossier (`sha256sum -c SHA256SUMS`,
  `./Wapititune --check-runtime`). En cas d’échec, `./rebuild-native --check`, puis
  seulement après accord `./rebuild-native --build NOUVEAU_DOSSIER` si possible.
  Lancer `./Wapititune --choose-library`, **Choisir un fichier ITL…** et ouvrir
  la COPIE DE TRAVAIL en consultation directe, champs de chemin vides. Ne pas
  créer de nouvelle bibliothèque à partir du disque : cela ne recrée pas les
  listes. L’ITL historique et les médias restent intacts.
- [ ] Comparer d'abord les deux copies ITL/XML. Noter nombre de titres, identités
  persistantes, nombre/noms des listes, ordre et doublons. Le parseur ITL
  demeure expérimental. Les dates XML gardent priorité : notre échantillon
  iTunes 12.10.11 a montré un décalage constant de cinq heures dans l'ITL,
  non résolu pour toutes les époques/saisons.
- [ ] Si l’ITL est refusé, arrêter cette voie; envisager plus tard un aperçu XML
  indépendant, pas une réécriture de l’ITL historique.
- [ ] **Fichier → Bibliothèque → Migration ITL historique (lecture seule)…** :
  préciser chaque ancien préfixe Windows/UNC et son dossier Linux déjà monté,
  puis prévisualiser. Résoudre collisions/ambiguïtés; les références absentes
  ou divergentes ne sont jamais réécrites. Présence et taille ne prouvent pas
  le contenu. Confirmer seulement les règles vérifiées. Le nouvel index privé
  reste en lecture seule; fermer la revue conserve la consultation originale.
- [ ] Vérifier sur plusieurs listes : 40k+ titres s'ils existent vraiment,
  dossiers imbriqués, artistes/genres/albums, deux morceaux au même titre,
  même morceau répété dans une liste, ordre exact, pochettes, notes, écoutes,
  dates et liens. Noter tout champ absent ou différence avant de poursuivre.
- [ ] Essai de lecture d'un seul fichier local choisi par mon père s'il le
  désire, puis lecture/pause, contrôle volume et recherche. Ne pas réécrire
  les tags des médias. Tester les listes éditables séparément dans une nouvelle
  bibliothèque indépendante, avec références (recommandé) ou copie organisée
  explicitement confirmée vers un dossier média externe à la gestion ITL.

### 4. Première inspection Apple (séance séparée, après accord explicite)

- [ ] Confirmer modèle et version iOS/iPadOS de l'iPad, iPod touch et éventuellement
  iPhone. Le dernier iPod touch est vraisemblablement génération 7 : à vérifier,
  pas supposer iOS récent ni protocole compatible.
- [ ] Demander l'accord explicite de l'utilisateur pour une détection/inspection
  USB en lecture seule. Ne jamais accepter automatiquement un appairage,
  activer une synchronisation ou utiliser un montage lecture-écriture.
- [ ] Aucun changement de l'app native Music/iPod. Pas d'app compagnon.
- [ ] Valider la possibilité d'une copie cohérente de la base native Music et
  du WAL associé par transport de lecture seule. Si appareil verrouillé,
  schéma inconnu, permissions manquantes ou données incohérentes : arrêter.
- [ ] Examiner la copie seulement. Comparer une petite liste test sur l'iPad
  avec ses entrées exactes et la bibliothèque ITL/XML. Aucun rapprochement
  basé uniquement sur titre/artiste; ambiguïtés bloquées et expliquées.
- [ ] Valider la même logique sur l'iPod touch en lecture seule, sans écraser
  ni supprimer sa musique. Pas de commandes ATC, pas d'écriture MediaLibrary,
  pas de jailbreak, pas de remise à zéro.

### 5. Parcours iPad → RockDock → iPod touch (objectif, pas encore autorisé)

L'import d'une liste XML autonome avec identités vérifiées dans le catalogue
RockDock fonctionne. Le retour vers iTunes Legacy via fichier XML a été
testé sur une liste réelle de test [A, B, A] : ordre et répétition préservés;
iTunes crée un nouvel identifiant de liste à la réimportation. Cela ne prouve
pas la synchronisation USB Apple.

Le premier transfert physique sera une autre étape, uniquement si le vrai
protocole de synchronisation **natif** iPad/iPod est validé, si l'inventaire
réel et la stratégie de restauration sont démontrés, et si mon père approuve
le plan précis. Prévisualiser d'abord le transfert d'une petite liste; réutiliser
les morceaux présents sans doublon; aucun effacement ni transfert automatique.
Si une étape reste incertaine, conserver la VM pour ce besoin et travailler sur
une copie ou une simulation clairement étiquetée.

### Résultat à noter ensemble

| Contrôle | Résultat |
|---|---|
| Sauvegardes, copies et empreintes | ☐ |
| Numéro version iTunes/ITL et versions appareils | ☐ |
| Identités et ordres des listes concordants | ☐ |
| Chemins musique et dates cohérents | ☐ |
| Lecture locale et navigation validées | ☐ |
| Inventaire USB lecture seule démontré | Non testé aujourd'hui |
| Synchronisation physique native sûre | Non autorisée/non validée |

**Aucune suppression de la VM tant que le parcours habituel du père ne
fonctionne pas réellement avec ses propres appareils.** Ce document ne
demande ni accès RustDesk immédiat ni connexion d'appareil aujourd'hui.

### Précisions pour le premier essai Apple

Apple précise qu'une [sauvegarde locale de l'appareil](https://support.apple.com/en-gb/108771)
n'inclut pas les morceaux MP3/CD synchronisés depuis l'ordinateur. Une
sauvegarde seule ne suffit donc pas à promettre le retour exact de l'iPod :
garder la collection d'origine et ses listes, l'ITL, les réglages et la VM.
Avant la première connexion, vérifier avec mon père que
[la synchronisation automatique iTunes](https://support.apple.com/en-ge/guide/itunes/itns34267c28/windows)
n'entrera pas en conflit avec l'inspection. Ne modifier aucun réglage sans
lui ; ne jamais brancher un appareil au logiciel de test si la VM le capture
automatiquement. Pour un appareil déjà autorisé, l'outil AFC de laboratoire
optionnel sait uniquement tenter une double copie privée DB/WAL via une
relation de confiance **déjà établie** ; ni appairage ni écriture. Il reste
non testé sur un appareil réel, et le schéma iOS 15 demeure inconnu. Si la relation de confiance existe seulement dans la VM Windows, ne pas
copier ses données d’appairage vers Linux : attendre que le propriétaire
choisisse une procédure de confiance prise en charge. Si l'accès
échoue, arrêter : ne pas accepter une demande de confiance pour lui, faire de
mise à jour, supprimer le jumelage existant ou forcer l'accès. La section
Gestion des appareils de Wapititune montre ensuite l'aperçu des copies et les
candidats uniquement.
