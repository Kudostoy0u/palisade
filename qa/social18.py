"""Two isolated installations. Exercise the actual lobby, match client and quick chat.

Run python3 qa/social18.py for loopback with a matching Party 18 server.
Only --live contacts the game's bundled online service.
"""
from argparse import ArgumentParser
from pathlib import Path
from secrets import token_hex
from tempfile import TemporaryDirectory
import os
import socket
import subprocess
import time


def check(app, server, root, live):
    players = []
    run_id = token_hex(4)
    host_name = 'Ada' + run_id
    guest_name = 'Bo' + run_id
    network = []
    deadline = time.monotonic() + 240

    def launch(label, args):
        with (root / f'{label}.log').open('w') as log:
            process = subprocess.Popen(args, env=dict(os.environ, PALISADE_HOME=str(root / label)),
                                       stdout=log, stderr=subprocess.STDOUT)
        players.append((label, process))

    def wait_for(file):
        while not (root / file).is_file():
            for label, process in players:
                if process.poll() is not None:
                    raise RuntimeError(f'{label} stopped before {file} appeared')
            if time.monotonic() > deadline:
                raise TimeoutError(file)
            time.sleep(0.1)

    def client(label, name, script):
        path = root / f'{label}.pal'
        steps = f'party open; until lobby 140; {script}; until screen=Playing 150; wait 2; expect living; expect party=2; expect alive>2; quit'
        path.write_text('\n'.join(step.strip() for step in steps.split(';')) + '\n')
        launch(label, [app, '--mute', '--verbose', *network, '--name', name, '--script', path])

    try:
        if not live:
            (root / 'till').write_text(str(int(time.time()) + 480))
            with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as sock:
                sock.bind(('127.0.0.1', 0))
                port = str(sock.getsockname()[1])
            launch('server', [server, '--public', '--bind', '127.0.0.1', '--port', port,
                              '--run', root, '--actors', '24'])
            wait_for('door')
            network = ['--lobby', '127.0.0.1:' + port, '--keys', root / 'door']

        # The file signals that the host is online. The guest never reads the party code.
        client('host', host_name, f'party start; until party=1 30; party save {root}/ready; '
               'until wanted 150; party accept on; until friends_here 60; party invite 0; '
               'until party=2 60; until chat>=1 60; party phrase 1; until ready=1 60; ui play')
        wait_for('ready')
        client('guest', guest_name, f'party add {host_name.lower()}; until friends_here 60; '
               'until asked 60; party answer on; until party=2 60; until mode=1 60; '
               'party phrase 0; until chat>=2 60; ui play; until ready>=1 60')
        for label, process in reversed(players):
            if label != 'server' and process.wait(timeout=max(1, deadline - time.monotonic())):
                raise RuntimeError(f'{label} exited with {process.returncode}')
        for label in ('host', 'guest'):
            profile = root / label / 'support' / 'friends.cfg'
            if 'friend = ' not in profile.read_text():
                raise RuntimeError(f'{label} did not persist the friendship')
        print('Passed username lookup, acceptance, presence, invitation, two-way quick chat, ready, match and friend saves.')
    except Exception:
        for log in root.glob('*.log'):
            if log.name != 'server.log':
                print(log.name, log.read_text(errors='replace')[-1800:])
        raise
    finally:
        for _, process in players:
            if process.poll() is None:
                process.terminate()
                process.wait(timeout=10)


if __name__ == '__main__':
    dist = Path(__file__).resolve().parents[1] / 'dist'
    parser = ArgumentParser(description=__doc__)
    parser.add_argument('app', type=Path, nargs='?', default=dist / 'PALISADE Build 18.app')
    parser.add_argument('--server', type=Path, default=dist / 'Party 18' / 'pal_server')
    parser.add_argument('--live', action='store_true')
    args = parser.parse_args()
    binary = args.app / 'Contents' / 'MacOS' / 'PALISADE' if args.app.is_dir() else args.app
    with TemporaryDirectory(prefix='pal-social-', dir='/tmp') as tmp:
        check(binary, args.server, Path(tmp), args.live)
