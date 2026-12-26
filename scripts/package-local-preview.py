#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Assemble an already compiled private Linux/Qt test bundle. Never installs,
downloads or publishes. The host's Qt and system runtime remain dependencies."""
from pathlib import Path
import argparse
import hashlib
import os
import platform
import re
import shutil
import subprocess
import tempfile
import tomllib

ROOT=Path(__file__).resolve().parents[1]
def run(*args,cwd=ROOT):
    return subprocess.check_output(args,cwd=cwd,text=True).strip()
def digest(path):
    h=hashlib.sha256()
    with path.open('rb') as stream:
        for block in iter(lambda:stream.read(1024*1024),b''):h.update(block)
    return h.hexdigest()

def licenses(bundle):
    dep={}
    for root in (ROOT,ROOT/'qt-desktop'):
        for line in run('cargo','tree','--offline','--locked','--edges','normal,build','--prefix','none','--format','{p} | {l}',cwd=root).splitlines():
            name,license=line.split(' | ',1)
            match=re.match(r'^(\S+) v(\S+)',name)
            if not match: raise RuntimeError('Unrecognized cargo package line')
            dep[match.groups()]=license.removesuffix(' (*)')
    cargo_home=Path(os.environ.get('CARGO_HOME',Path.home()/'.cargo'))
    registry=cargo_home/'registry/src'
    checksums={}
    for lock in (ROOT/'Cargo.lock',ROOT/'qt-desktop/Cargo.lock'):
        for item in tomllib.loads(lock.read_text())['package']:
            if item.get('checksum'):
                key=(item['name'],item['version'])
                previous=checksums.setdefault(key,item['checksum'])
                if previous!=item['checksum']:raise RuntimeError(f"Inconsistent lock checksum for {key}")
    archives=bundle/'cargo-sources';archives.mkdir()
    manifest=[];missing=[];archive_count=0
    # Apache-2.0 text is standardized. Use the exact text shipped by an
    # existing cached crate, not another crate's MIT copyright notice.
    canonical_apache=next(iter(sorted(registry.glob('*/serde-1.0.230/LICENSE-APACHE'))),None)
    if canonical_apache is None:raise RuntimeError('Cached Apache-2.0 text unavailable')
    for (name,version),license in sorted(dep.items()):
        if name in ('rockdock','rockdock-qt'):
            manifest.append(f'{name} {version} | {license} | LICENSE')
            continue
        if name=='itl-rs': source=ROOT/'vendor/itl-rs'
        else:
            matches=sorted(registry.glob(f'*/{name}-{version}'))
            if not matches:
                missing.append(f'{name} {version}: source unavailable');continue
            source=matches[0]
            candidates=sorted((cargo_home/'registry/cache').glob(f'*/{name}-{version}.crate'))
            if not candidates:raise RuntimeError(f'Cached source archive missing: {name}-{version}')
            if digest(candidates[0])!=checksums.get((name,version)):raise RuntimeError(f'Lock checksum mismatch: {name}-{version}')
            shutil.copy2(candidates[0],archives/candidates[0].name);archive_count+=1
        files=[]
        for path in source.iterdir():
            if re.match(r'^(license|licence|copying|notice|copyright|unlicense|licenses)(?:[._-]|$)',path.name,re.I):
                if path.is_file(): files.append(path)
                elif path.is_dir(): files.extend(p for p in path.rglob('*') if p.is_file() and not p.is_symlink())
        target=bundle/'third-party'/f'{name}-{version}'
        if not files:
            # Build-only packages sometimes put license terms in source
            # header or README. Preserve any such header rather than claiming
            # a missing full text was included.
            for readme in ('README.md','README','Cargo.toml'):
                p=source/readme
                if p.is_file(): files.append(p)
            missing.append(f'{name} {version}: no separate license file shipped in cached crate; Apache-2.0 standard text, declared license and original archive preserved')
            if 'Apache-2.0' not in license:raise RuntimeError(f'No separately named license and no Apache-2.0 option: {name}')
            target.mkdir(parents=True,exist_ok=True);shutil.copyfile(canonical_apache,target/'Apache-2.0_STANDARD.txt')
            headers=set()
            for candidate in source.rglob('*'):
                if candidate.is_file() and not candidate.is_symlink() and candidate.suffix in ('.rs','.h','.hpp','.cpp','.c','.md') and candidate.stat().st_size<2*1024*1024:
                    for line in candidate.read_text(errors='replace').splitlines():
                        if 'SPDX-FileCopyrightText:' in line or 'SPDX-FileContributor:' in line or 'SPDX-License-Identifier:' in line:
                            headers.add(line.strip())
            (target/'SOURCE-SPDX.txt').write_text('-- Original cached source header declarations (deduplicated) --\n'+'\n'.join(sorted(headers))+'\n')
        for p in files:
            if p.is_symlink():continue
            dst=target/p.relative_to(source);dst.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(p,dst)
        manifest.append(f'{name} {version} | {license} | third-party/{name}-{version}')
    (bundle/'THIRD_PARTY.md').write_text(
        'Cargo dependencies (normal + build, selected host target) and declared license expressions.\n'
        'System Qt6/SQLite and other dynamically linked libraries are not bundled.\n'+f'{archive_count} exact Cargo registry source archives included, checked against Cargo.lock.\n\n'+'\n'.join(manifest)+
        '\n\nLicense file audit exceptions (if any):\n'+('\n'.join(missing) or 'None')+'\n')
    return len(dep),missing

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('destination',type=Path,help='New directory for the private test bundle')
    parser.add_argument('--build-commit',required=True,help='Git commit used for compilation')
    args=parser.parse_args()
    dest=args.destination.expanduser().resolve()
    if dest.exists() or not dest.parent.is_dir():raise RuntimeError('Choose a new destination in an existing directory')
    if run('git','status','--porcelain'):raise RuntimeError('Commit local changes first; package only tracked source')
    head=run('git','rev-parse','HEAD');build=run('git','rev-parse',args.build_commit)
    # Changes to package scripts/docs do not alter compiled binaries.
    changed=run('git','diff','--name-only',build,head,'--','Cargo.toml','Cargo.lock','src','vendor','qt-desktop/Cargo.toml','qt-desktop/Cargo.lock','qt-desktop/src','qt-desktop/qml','qt-desktop/build.rs')
    if changed:raise RuntimeError('Compiled source changed after build: '+changed)
    with tempfile.TemporaryDirectory(prefix='.rockdock-package-',dir=dest.parent) as td:
        stage=Path(td)/'bundle';stage.mkdir();(stage/'bin').mkdir()
        for rel,name in (('target/release/rockdock','rockdock'),('qt-desktop/target/release/rockdock-qt','rockdock-qt')):
            src=ROOT/rel
            if not src.is_file():raise RuntimeError(f'Build release first: {rel}')
            shutil.copy2(src,stage/'bin'/name)
        # Standard desktop resources, included but deliberately not installed.
        # The portable launcher remains user-controlled; the desktop entry's
        # Exec is suitable when the CLI is installed on PATH.
        apps=stage/'share/applications';apps.mkdir(parents=True)
        icons=stage/'share/icons/hicolor/scalable/apps';icons.mkdir(parents=True)
        assets=ROOT/'qt-desktop/assets'
        shutil.copy2(assets/'io.github.radio0but.Wapititune.desktop',apps/'io.github.radio0but.Wapititune.desktop')
        shutil.copy2(assets/'wapititune.svg',icons/'io.github.radio0but.Wapititune.svg')
        launcher=stage/'RockDock'
        launcher.write_text('#!/bin/sh\nset -eu\nhere=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)\nexec "$here/bin/rockdock-qt" "$@"\n')
        launcher.chmod(0o755)
        shutil.copyfile(ROOT/'LICENSE',stage/'LICENSE')
        shutil.copyfile(ROOT/'README.md',stage/'SOURCE-README.md')
        shutil.copyfile(ROOT/'DEVICE_SYNC.md',stage/'DEVICE_SYNC.md')
        subprocess.run(['git','archive','--format=tar.gz','--prefix=RockDock-source/',f'--output={stage/"source.tar.gz"}',head],cwd=ROOT,check=True)
        ldd=[]
        for name in ('rockdock','rockdock-qt'):
            output=run('ldd',str(stage/'bin'/name))
            if 'not found' in output:raise RuntimeError(f'Runtime dependency missing: {name}\n{output}')
            ldd.append(f'[{name}]\n{output}')
        qml=Path(run('qmake6','-query','QT_INSTALL_QML'));qt=run('qmake6','-query','QT_VERSION')
        required=['QtQuick','QtQuick/Controls','QtQuick/Layouts','QtQuick/Dialogs','QtMultimedia','QtCore']
        absent=[p for p in required if not (qml/p/'qmldir').is_file()]
        if absent:raise RuntimeError('Missing Qt QML runtime modules: '+', '.join(absent))
        (stage/'RUNTIME.txt').write_text(f'Host architecture: {platform.machine()}\nQt version: {qt}\n{run("ldd","--version").splitlines()[0]}\nQML runtime modules: '+', '.join(required)+'\nOptional Plasma global menu: Qt/labs/platform (Qt.labs.platform); local menu fallback if unavailable.\n\n'+'\n\n'.join(ldd)+'\n')
        count,missing=licenses(stage)
        (stage/'README-TEST.txt').write_text(
            f'RockDock 0.2.0-alpha.1 — aperçu privé, révision {build[:7]}, pas une publication.\n'
            'Conceptualisé par Marc-André Legault avec assistance des outils IA OpenAI (ChatGPT, Codex et Dot). Licence AGPL-3.0-only.\n'
            'Aucune affiliation Apple. Source du projet, archives Cargo actives vérifiées et notices tierces incluses.\n\n'
            f'Commit de compilation : {build}\nCommit de source : {head}\nQt {qt}, {platform.machine()}, Linux.\n'
            'Les bibliothèques système ne sont pas embarquées : vérifier RUNTIME.txt. Testé sur cet hôte seulement.\n'
            'Lancer ./RockDock ; chemin SQLite optionnel ; garder Ctrl (ou Maj) au lancement ou --choose-library pour choisir.\n'
            'La commande ./bin/rockdock --help décrit la CLI. Aucun besoin de droits administrateur.\n'
            'Pour essayer, utiliser une copie de la bibliothèque ITL/XML et un nouveau catalogue, mode références.\n'
            'Ne pas brancher/synchroniser un appareil Apple pour ce test. Sauvegarder la bibliothèque et garder iTunes/VM intacts.\n'
            'La compatibilité ITL expérimentale et les simulations ne certifient PAS la synchronisation native iPad/iPod.\n'
            'Ce paquet accepte les catalogues locaux schéma 1 et 2. Le premier retrait de morceaux passe au schéma 2.\n'
            'L’ancien aperçu c6a76b6 est conservé sans modification et ne doit pas ouvrir un catalogue schéma 2.\n'
            'Cette révision conserve l’association historique vérifiée/annulable, retrait réversible, diagnostics doublons/absents et reprise facultative.\n'
            'Grille d’albums : pochettes carrées, titre et artiste distincts; menu global Plasma et Ctrl+M avec repli local. Validé sous KWin virtuel, pas sur le panneau physique.\n'
            'Utiliser une copie de travail indépendante pour comparer les deux versions. Aucun fichier audio n’est supprimé.\n'
            'Voir DEVICE_SYNC.md et SOURCE-README.md. Aucun export audio ni fichier de collection personnelle dans ce lot.\n')
        sums=[f'{digest(p)}  {p.relative_to(stage).as_posix()}' for p in sorted(stage.rglob('*')) if p.is_file()]
        (stage/'SHA256SUMS').write_text('\n'.join(sums)+'\n')
        subprocess.run(['sha256sum','--quiet','-c','SHA256SUMS'],cwd=stage,check=True)
        # Existing destination is never replaced; use exclusive directory
        # creation and copy only our staged content into it.
        os.mkdir(dest,0o700)
        for p in stage.iterdir():
            if p.is_dir(): shutil.copytree(p,dest/p.name)
            else: shutil.copy2(p,dest/p.name)
        subprocess.run(['sha256sum','--quiet','-c','SHA256SUMS'],cwd=dest,check=True)
        print(f'Private local preview: {dest}; {len(sums)} hashed files, {count} Cargo packages; license audit exceptions: {len(missing)}')
        for item in missing:print('NOTICE:',item)
if __name__=='__main__':main()
