#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Assemble an already compiled private Linux/Qt test bundle. Never installs,
downloads or publishes. The host's Qt and system runtime remain dependencies."""
from pathlib import Path
import argparse
import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
import tempfile
import tarfile
import tomllib

ROOT=Path(__file__).resolve().parents[1]
def run(*args,cwd=ROOT):
    return subprocess.check_output(args,cwd=cwd,text=True).strip()
def digest(path):
    h=hashlib.sha256()
    with path.open('rb') as stream:
        for block in iter(lambda:stream.read(1024*1024),b''):h.update(block)
    return h.hexdigest()

def source_archive(bundle, head):
    # Corresponding source is every tracked file except explicitly private
    # progress/session notes. Do not silently drop new build inputs.
    private_docs={'ROADMAP/PROGRESS.md','ROADMAP/FIRST_FAMILY_TEST_FR.md'}
    tracked=subprocess.check_output(['git','ls-tree','-r','-z','--name-only',head],cwd=ROOT).decode().split('\0')
    paths=sorted(p for p in tracked if p and p not in private_docs)
    archive=bundle/'source.tar.gz'
    subprocess.run(['git','archive','--format=tar.gz','--prefix=Wapititune-source/',f'--output={archive}',head,'--',*paths],cwd=ROOT,check=True)
    synthetic={
        'tests/fixtures/synthetic-silence.flac':'c47ed5dbe255701328f28b58fbe7408a70ae2ad20057089b5393253a00eab946',
        'tests/fixtures/synthetic-silence.m4a':'4c68f7af09067408ba7318c5fa95855c99f989281092dae9733be98ff5666fc1',
        'tests/fixtures/synthetic-silence.mp3':'65c265cb9e6a55218401cd6500a6def651c3ed4247e6ece27c54614211ec6f21',
    }
    text_ext={'.rs','.py','.toml','.lock','.md','.json','.xml','.h','.hpp','.c','.cpp','.cc','.qml','.desktop','.qrc','.svg','.sh','.txt','.yml','.yaml','.cmake','.css','.js','.ts'}
    manifest=[];seen=set()
    with tarfile.open(archive,'r:gz') as tf:
        for item in tf:
            prefix='Wapititune-source/'
            if item.isdir() and item.name==prefix.rstrip('/'):continue
            if not item.name.startswith(prefix):raise RuntimeError(f'Unexpected source member: {item.name}')
            path=item.name[len(prefix):]
            if item.isdir():continue
            if not item.isfile() or not path or path not in paths or path in seen:
                raise RuntimeError(f'Non-regular/unexpected source archive member: {path}')
            seen.add(path)
            parts=Path(path).parts
            if any(part in {'.git','.cargo','target','__pycache__','screenshots','logs','private'} or part.startswith('.env') for part in parts):
                raise RuntimeError(f'Potential private/cache source archive member: {path}')
            if not re.fullmatch(r'[A-Za-z0-9_./+ -]+',path) or item.size>4*1024*1024:
                raise RuntimeError(f'Unexpected path or oversized source member: {path}')
            data=tf.extractfile(item).read();sha=hashlib.sha256(data).hexdigest()
            if path in synthetic:
                if sha!=synthetic[path]:raise RuntimeError(f'Synthetic silence fixture changed: {path}')
            elif Path(path).suffix.lower() not in text_ext and Path(path).name not in {'LICENSE','.gitignore','Makefile','CMakeLists.txt'}:
                raise RuntimeError(f'Non-source/binary asset needs explicit audit: {path}')
            else:
                text=data.decode('utf-8')
                if ('/home/'+'uldarik/') in text or ('Jellyfin'+' Media') in text or ('radio0but'+'@gmail.com') in text:
                    raise RuntimeError(f'Private local path/account marker detected: {path}')
            manifest.append(f'{sha}  {path}')
    if seen!=set(paths):raise RuntimeError('Source archive does not cover intended tracked files')
    (bundle/'SOURCE-MANIFEST.sha256').write_text('\n'.join(sorted(manifest,key=lambda line:line[66:]))+'\n')
    return len(seen)

def offline_registry(bundle,checksums,dep,cargo_home):
    """Copy only locked public crates.io index names/config, never a Cargo
    home/config/credential file. Verify resolution using a fresh Cargo home;
    add any exact, checksum-verified archive needed by the resolver itself."""
    candidates=sorted((cargo_home/'registry/index').glob('index.crates.io-*'))
    index=next((p for p in candidates if (p/'config.json').is_file() and (p/'.cache').is_dir()),None)
    if index is None:raise RuntimeError('Public sparse crates.io index cache unavailable')
    config=json.loads((index/'config.json').read_text())
    if config!={'dl':'https://static.crates.io/crates','api':'https://crates.io'}:
        raise RuntimeError('Unexpected registry configuration; refusing to bundle it')
    seed=bundle/'cargo-index'/index.name
    seed.mkdir(parents=True);shutil.copyfile(index/'config.json',seed/'config.json')
    for name in sorted({n for n,_ in checksums}):
        if not re.fullmatch(r'[a-z0-9_-]+',name):raise RuntimeError(f'Unexpected crate name: {name}')
        sub=f'1/{name}' if len(name)==1 else f'2/{name}' if len(name)==2 else f'3/{name[0]}/{name}' if len(name)==3 else f'{name[:2]}/{name[2:4]}/{name}'
        src=index/'.cache'/sub;dst=seed/'.cache'/sub
        if not src.is_file() or src.is_symlink():raise RuntimeError(f'Public registry index missing {name}')
        dst.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(src,dst)
    with tempfile.TemporaryDirectory(prefix='.cargo-offline-resolution-',dir=bundle.parent) as td:
        home=Path(td);shutil.copytree(seed,home/'registry/index'/index.name)
        cache=home/'registry/cache'/index.name;cache.mkdir(parents=True)
        def add(key):
            name,version=key;src=cargo_home/'registry/cache'/index.name/f'{name}-{version}.crate'
            if not src.is_file() or src.is_symlink() or digest(src)!=checksums.get(key):
                raise RuntimeError(f'Exact public Cargo archive missing or unverified: {name}-{version}')
            shutil.copyfile(src,cache/src.name)
        for key in sorted(dep):
            if key in checksums:add(key)
        env=os.environ|{'CARGO_HOME':str(home),'CARGO_NET_OFFLINE':'true','CARGO_REGISTRIES_CRATES_IO_PROTOCOL':'sparse','CARGO_TERM_COLOR':'never'}
        for root in (ROOT,ROOT/'qt-desktop'):
            for _ in range(30):
                result=subprocess.run(['cargo','tree','--offline','--locked','--edges','normal,build'],cwd=root,env=env,capture_output=True,text=True)
                if not result.returncode:break
                match=re.search(r'failed to download `([^ ]+) v([^`]+)`',result.stderr)
                if not match or match.groups() in dep:
                    raise RuntimeError('Clean offline Cargo resolution failed: '+result.stderr)
                key=match.groups();add(key)
                name,version=key
                manifest=cargo_home/'registry/src'/index.name/f'{name}-{version}'/'Cargo.toml'
                if not manifest.is_file():raise RuntimeError(f'Additional resolver source not locally unpacked: {key}')
                dep[key]=tomllib.loads(manifest.read_text())['package']['license']
            else:raise RuntimeError('Clean offline Cargo resolution exceeded retry limit')
    return index.name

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
                if item.get('source')!='registry+https://github.com/rust-lang/crates.io-index':raise RuntimeError('Unexpected registry source in lockfile')
                key=(item['name'],item['version'])
                previous=checksums.setdefault(key,item['checksum'])
                if previous!=item['checksum']:raise RuntimeError(f"Inconsistent lock checksum for {key}")
    index_name=offline_registry(bundle,checksums,dep,cargo_home)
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
            candidates=sorted((cargo_home/'registry/cache'/index_name).glob(f'{name}-{version}.crate'))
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
        'Cargo dependencies (normal + build, selected host target, and any additional offline resolver archives) and declared license expressions.\n'
        'System Qt6/SQLite and other dynamically linked libraries are not bundled.\nPublic sparse registry metadata covers locked names only; no user Cargo configuration, credentials or build cache is included.\nClean offline dependency resolution verified for both Rust packages.\n'+f'{archive_count} exact Cargo registry source archives included, checked against Cargo.lock.\n\n'+'\n'.join(manifest)+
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
    changed=run('git','diff','--name-only',build,head,'--','Cargo.toml','Cargo.lock','src','vendor','qt-desktop/Cargo.toml','qt-desktop/Cargo.lock','qt-desktop/src','qt-desktop/qml','qt-desktop/assets','qt-desktop/build.rs')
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
        launcher=stage/'Wapititune'
        launcher.write_text('#!/bin/sh\nset -eu\nhere=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)\nif [ "${1:-}" = --check-runtime ]; then shift; exec "$here/check-runtime" "$@"; fi\nexec "$here/bin/rockdock-qt" "$@"\n')
        launcher.chmod(0o755)
        shutil.copyfile(ROOT/'scripts/check-family-runtime.sh',stage/'check-runtime');(stage/'check-runtime').chmod(0o755)
        shutil.copyfile(ROOT/'scripts/rebuild-family-native.sh',stage/'rebuild-native');(stage/'rebuild-native').chmod(0o755)
        shutil.copyfile(ROOT/'LICENSE',stage/'LICENSE')
        shutil.copyfile(ROOT/'README.md',stage/'SOURCE-README.md')
        shutil.copyfile(ROOT/'DEVICE_SYNC.md',stage/'DEVICE_SYNC.md')
        source_count=source_archive(stage,head)
        ldd=[]
        for name in ('rockdock','rockdock-qt'):
            output=run('ldd',str(stage/'bin'/name))
            if 'not found' in output:raise RuntimeError(f'Runtime dependency missing: {name}\n{output}')
            ldd.append(f'[{name}]\n'+re.sub(r' \(0x[0-9a-fA-F]+\)','',output))
        qml=Path(run('qmake6','-query','QT_INSTALL_QML'));qt=run('qmake6','-query','QT_VERSION')
        required=['QtQuick','QtQuick/Window','QtQuick/Controls','QtQuick/Layouts','QtQuick/Dialogs','QtMultimedia','QtCore']
        absent=[p for p in required if not (qml/p/'qmldir').is_file()]
        if absent:raise RuntimeError('Missing Qt QML runtime modules: '+', '.join(absent))
        requirements={}
        for name in ('rockdock','rockdock-qt'):
            info=run('readelf','--version-info',str(stage/'bin'/name))
            requirements[name]=', '.join(sorted(set(re.findall(r'(?:GLIBC|GLIBCXX|CXXABI)_[0-9.]+',info))))
        (stage/'RUNTIME.txt').write_text(f'Host architecture: {platform.machine()}\nQt version: {qt}\n{run("ldd","--version").splitlines()[0]}\nQML runtime modules: '+', '.join(required)+'\nOptional Plasma global menu: Qt/labs/platform (Qt.labs.platform); local menu fallback if unavailable.\n\nSymbol versions by executable:\n'+'\n'.join(f'{k}: {v}' for k,v in requirements.items())+'\n\n'+'\n\n'.join(ldd)+'\n')
        count,missing=licenses(stage)
        provenance={'schema':1,'status':'private local preview; not a public release','build_commit':build,'source_commit':head,'source_file_count':source_count,'source_archive_sha256':digest(stage/'source.tar.gz'),'source_manifest_sha256':digest(stage/'SOURCE-MANIFEST.sha256'),'lockfile_sha256':{rel:digest(ROOT/rel) for rel in ('Cargo.lock','qt-desktop/Cargo.lock')},'toolchain':{'rustc':run('rustc','--version'),'cargo':run('cargo','--version'),'Qt':qt,'architecture':platform.machine(),'dynamic_runtime':run('ldd','--version').splitlines()[0]},'binary':{name:{'sha256':digest(stage/'bin'/name),'size':(stage/'bin'/name).stat().st_size,'ELF_symbol_versions':requirements[name]} for name in ('rockdock','rockdock-qt')},'offline_resolution':{'verified':True,'cargo_package_count':count,'license_audit_exceptions':len(missing)},'note':'Build commit declared by builder, compiled-source diff checked; runtime and smoke verification separately required.'}
        (stage/'PROVENANCE.json').write_text(json.dumps(provenance,ensure_ascii=False,sort_keys=True,indent=2)+'\n')
        (stage/'README-TEST.txt').write_text(
            f'Wapititune — aperçu privé, révision {build[:7]}, pas une publication.\n'
            'Conceptualisé par Marc-André Legault avec assistance des outils IA OpenAI (ChatGPT, Codex et Dot). Licence AGPL-3.0-only.\n'
            'Aucune affiliation Apple. Source correspondante, archives Cargo actives vérifiées et notices tierces incluses.\n\n'
            f'Commit de compilation : {build}\nCommit de source : {head}\nQt {qt}, {platform.machine()}, Linux.\n'
            'Les bibliothèques système ne sont pas embarquées : vérifier RUNTIME.txt. Testé sur cet hôte seulement.\n'
            'Important : Qt utilise certaines ABI privées ; la version Qt de compilation doit être disponible.\n'
            'Ne pas copier des bibliothèques Qt/CachyOS vers une autre distribution : versions de glibc et CPU peuvent être incompatibles.\n'
            'Vérifier avant lancement : ./Wapititune --check-runtime (aucune installation ni modification).\n'
            'Si incompatibilité : ./rebuild-native --check, puis ./rebuild-native --build NOUVEAU_DOSSIER ; outils de compilation locaux requis.\n'
            'Une compilation cible n’est pas incluse dans le test matériel réel. Le script ne fait aucune installation système ni publication.\n'
            'Lancer ./Wapititune ; chemin ITL ou dossier iTunes facultatif ; garder Ctrl (ou Maj) au lancement ou --choose-library pour choisir.\n'
            'La commande ./bin/rockdock --help décrit la CLI interne. Aucun besoin de droits administrateur.\n'
            'Pour le premier essai, utiliser exclusivement une copie indépendante du dossier iTunes et conserver la bibliothèque et VM originales.\n'
            'La consultation directe ITL utilise un index privé dérivé : pas de scan intégral des médias, pas de copie ni réorganisation automatique.\n'
            'Ne pas brancher/synchroniser un appareil Apple pour ce premier test ; ne jamais choisir Effacer et synchroniser.\n'
            'Les fonctions expérimentales et simulations ne certifient PAS la synchronisation native iPad/iPod.\n'
            'Voir GUIDE-ESSAI.txt, DEVICE_SYNC.md et SOURCE-README.md pour les étapes et limites ; PROVENANCE.json et SOURCE-MANIFEST.sha256 pour l’origine du code. Aucun fichier de collection personnelle dans ce lot.\n')
        shutil.copyfile(ROOT/'scripts/family-test-guide.txt',stage/'GUIDE-ESSAI.txt')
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
