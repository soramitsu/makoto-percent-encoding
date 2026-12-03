"""Compare a Makoto source-package consumer with Rust percent-encoding 2.3.2."""

import argparse
import subprocess
from pathlib import Path


HERE = Path(__file__).resolve().parent


def run(*command) -> list[bytes]:
    return subprocess.run(command, cwd=HERE, check=True, stdout=subprocess.PIPE).stdout.splitlines()


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--kamotsu", type=Path, default=HERE.parents[2] / "target/debug/kamotsu")
    parser.add_argument("--backend", choices=("both", "interpreter", "native"), default="both")
    args = parser.parse_args()
    kamotsu = args.kamotsu.resolve()
    expected = run("cargo", "run", "--locked", "--offline", "--quiet")
    if len(expected) != 9:
        raise ValueError("Unexpected Rust vector count")
    if args.backend in ("both", "interpreter"):
        if run(kamotsu, "run") != expected:
            raise ValueError("Interpreted percent encoding differs from Rust")
        print("Interpreter matched all nine Rust records.", flush=True)
    if args.backend in ("both", "native"):
        run(kamotsu, "build")
        if run(HERE / "target/debug/percent_vectors") != expected:
            raise ValueError("Checked native percent encoding differs from Rust")
        print("Checked native output matched all nine Rust records.")


if __name__ == "__main__":
    main()
