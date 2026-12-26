# Inventaire local d’un ancien iTunesDB (outil expérimental optionnel)

Ce n’est **pas** une prise en charge des iPod touch, iPad ou iPhone, ni une synchronisation. Le système portable de l’iPod touch de dernière génération (iOS 15) requiert une voie native distincte, toujours en attente de la validation matérielle. Un ancien iPod touch n’est pas un iPod à molette, même si les deux portent le nom « iPod ». Conserver iTunes/VM pour les appareils de la famille.

## État des dépendances et preuves

* [libgpod](https://github.com/gtkpod/libgpod) 0.8.3 : historique, lecture/écriture des iPod classiques ; compatibilité Touch décrite comme partielle à l’époque. La bibliothèque C et ses en-têtes ne sont pas installés sur notre hôte. Certaines opérations sur un volume monté peuvent modifier des fichiers d’état ; pas de montage ni de bibliothèque C ajoutée à Wapititune.
* [pygpod 0.2.3](https://pypi.org/project/pygpod/0.2.3/) (26 octobre 2026), [source Bionded](https://github.com/Bionded/pygpod), LGPL-2.1-or-later. L’auteur signale des tests matériels sur Classic 6G 80 Go et Classic 7G 160 Go sous Linux ; d’autres modèles ont des tests sur volumes émulés. iPod touch/iPhone/iPad explicitement exclus ; nano 5G–7G non pris en charge par ce projet. Ce ne sont pas nos tests matériels.
* Le parseur binaire pur Python peut lire une copie indépendante, sans monter un volume ni ouvrir une session Database. Le contexte Database monté peut procéder à des écritures en sortie : notre utilitaire n’y fait jamais appel. Aucune dépendance installée ni ajoutée au binaire principal Rust/Qt. Le téléchargement du wheel vérifié ci-dessous reste séparé, non inclus dans Wapititune. [iOpenPod](https://github.com/TheRealSavi/iOpenPod) et [libopod-rs 0.1.0](https://docs.rs/crate/libopod-rs/0.1.0) sont d’autres pistes classiques, pas une preuve iOS15 ; aucune intégration physique retenue ici.

## Utilisation développeur, copie locale seulement

Obtenir uniquement le [wheel exact de PyPI](https://files.pythonhosted.org/packages/6e/81/c7c6d6d7aa0621baee1d8e7bd87266cd97416c154fa71dbe573e56861be9/pygpod-0.2.3-py3-none-any.whl), nom `pygpod-0.2.3-py3-none-any.whl`, SHA256 `a7c8ed77bc9ff58260d653e93cfb7d138d2f20ecb5c4109089a0ac983276e355`. Ne pas installer le paquet ni ses extras. Vérification du wheel dans l’utilitaire puis import des octets scellés en mémoire Linux. Exécuter **sur une copie** du fichier (pas le volume iPod) avec Python Linux en mode isolé, sans réseau/USB et avec sources accessibles uniquement en lecture dans un sandbox. Exemple bwrap, après avoir placé la copie et le wheel vérifié dans un dossier privé :

```sh
umask 077
bwrap --unshare-all --die-with-parent --new-session --clearenv \
  --ro-bind /usr /usr --ro-bind /etc /etc \
  --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib /lib64 \
  --dev /dev --proc /proc --tmpfs /tmp --dir /home --dir /home/test \
  --ro-bind "$PWD" /repo --ro-bind /CHEMIN/PRIVE/COPIES /copies \
  --setenv HOME /home/test --setenv PATH /usr/bin:/bin --chdir /repo \
  python3 -I -S -B scripts/inspect-classic-itunesdb.py /copies/iTunesDB \
  --parser-wheel /copies/pygpod-0.2.3-py3-none-any.whl --confirm-local-copy
```

Sortie JSON sur stdout uniquement : métadonnées, identifiants locaux (track ID, DBID, playlist ID), ordre exact des occurrences (A–B–A), chemins d’origine descriptifs uniquement. Aucun `Location` jouable, aucune association au PID hôte, aucun accès audio/illustration, aucun fichier écrit par l’utilitaire. Ne jamais traiter les identifiants iPod comme des PID iTunes hôtes sans mappage vérifié. Les listes intelligent/podcast sont signalées sans évaluation, sans transfert. Les sections annexes reconnues sont explicitement ignorées : aucun import On-The-Go, statistiques seules, pochettes ou CDB compressée. Aucun contrôle de signature, pas d’identification matérielle. L’inventaire n’est ni une sauvegarde restaurable ni un outil de synchronisation. Les chemins/fichiers et les titres peuvent être privés, ne pas publier le rapport sans permission.

Format accepté étroit : uncompressed LE iTunesDB `mhbd`, versions 25 et 48, sections principales 1 et 2, limites 64 MiB, 100 000 pistes, 4096 listes, 300 000 occurrences. Refuse incohérence, version inconnue, sections primaires répétées, format ancien/Touch non validé, texte invalide, identifiants ambigus, membres orphelins, lien symbolique final et sources modifiées pendant la lecture. L’exclusion volontaire d’autres formats et de certaines variantes valides est préférable à un faux inventaire.

## Vérification

`python3 -I -S -B tests/classic_itunesdb_inventory.py /CHEMIN/PRIVE/pygpod-0.2.3-py3-none-any.whl` dans le même sandbox. Génération en mémoire de deux fixtures 25/48 avec le writer amont, **sans aucune donnée réelle ni périphérique**. Vérifier ordre A–B–A, IDs, champs Unicode, SHA source, refus de fichier tronqué ou avec données parasites, d’identités en double, de membres manquants, de SQLite/ITL, de version inconnue, de mauvais wheel, de lien, de fichier trop volumineux et de confirmation absente.

Toute acquisition sur un vrai iPod exige consentement du propriétaire, copie autonome vérifiée et autorisation distincte. L’écriture et l’effacement restent désactivés.
