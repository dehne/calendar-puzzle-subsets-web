#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Generate/check the small browser dataset from S4 CSVs; never run the solver."""
import argparse
import csv
from pathlib import Path
import hashlib

ROOT = Path(__file__).resolve().parent.parent
ORDER = 'FILPNTUVWXYZ'
DEFAULT = 'FILPNTUVY'

def records(path):
    with path.open(newline='') as source:
        rows = list(csv.DictReader(source))
    result = []
    for row in rows:
        identifier = row['subset']
        total = row['total_solutions']
        assert len(identifier) == 9 and len(set(identifier)) == 9
        assert ''.join(p for p in ORDER if p in identifier) == identifier
        assert total.isascii() and total.isdecimal() and 0 < int(total) <= 2**64 - 1
        result.append((identifier, int(total)))
    assert len(result) == len(set(p for p, _ in result)) == 61
    result.sort()
    maximum = max(total for _, total in result)
    assert [p for p, total in result if total == maximum] == [DEFAULT]
    return result

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--statistics', type=Path, default=ROOT/'data/source/s4-subset-statistics.csv')
    parser.add_argument('--counts', type=Path, help='Optionally cross-check the complete S4 count matrix.')
    parser.add_argument('--screen', type=Path, help='Optionally verify the original S2 successful-subset list.')
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    result = records(args.statistics)
    if args.counts:
        with args.counts.open(newline='') as source:
            reader = csv.reader(source)
            header = next(reader)
            months = 'Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split()
            dates = [f'{m}-{d:02}' for m, n in zip(months, [31,29,31,30,31,30,31,31,30,31,30,31]) for d in range(1,n+1)]
            assert header == ['subset', *dates]
            totals = {}
            for row in reader:
                assert len(row) == 367 and row[0] not in totals
                assert all(v.isascii() and v.isdecimal() and int(v) > 0 for v in row[1:])
                totals[row[0]] = sum(map(int, row[1:]))
            assert sorted(totals.items()) == result
    if args.screen:
        successful = args.screen.read_text().split('Successful nine-piece subsets:\n')[1].splitlines()
        assert sorted(s.replace(' ', '') for s in successful) == [p for p, _ in result]
        print('PASS: choices match all 61 successful S2 subsets.')
    output = 'subset,total_solutions\n' + ''.join(f'{p},{n}\n' for p, n in result)
    target = ROOT/'data/subsets.csv'
    if args.check:
        assert target.read_text() == output, 'Generated data differs; regenerate from verified S4 results.'
    else:
        target.write_text(output)
    print(f'PASS: 61 exact, distinct, alphabetically sorted subsets; default {DEFAULT} has {dict(result)[DEFAULT]} solutions.')
    print(f'Statistics SHA-256: {hashlib.sha256(args.statistics.read_bytes()).hexdigest()}')
    if args.counts:
        print(f'Count matrix SHA-256: {hashlib.sha256(args.counts.read_bytes()).hexdigest()}')
    if args.screen:
        print(f'S2 screening SHA-256: {hashlib.sha256(args.screen.read_bytes()).hexdigest()}')

if __name__ == '__main__':
    main()
