"""One benchmark cell in one fresh process: warm up, then time `threads` threads that each
convert every document of the workload once. Prints one JSON object."""

import argparse
import json
import sys
import threading
import time
from pathlib import Path
from typing import List

sys.path.insert(0, str(Path(__file__).resolve().parent))

import contenders  # noqa: E402
import workloads  # noqa: E402


def timed_run(contender: contenders.Contender, work: workloads.Workload, threads: int) -> float:
    converters = [contender.make(work.options, work.full) for _ in range(threads)]
    barrier = threading.Barrier(threads + 1)
    errors: List[BaseException] = []

    def worker(convert: contenders.Convert) -> None:
        barrier.wait()
        try:
            for doc in work.docs:
                convert(doc)
        except BaseException as e:  # reported and re-raised by the main thread
            errors.append(e)

    pool = [threading.Thread(target=worker, args=(c,)) for c in converters]
    for t in pool:
        t.start()
    barrier.wait()
    start = time.perf_counter()
    for t in pool:
        t.join()
    elapsed = time.perf_counter() - start
    if errors:
        raise errors[0]
    return elapsed


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--contender", required=True)
    parser.add_argument("--workload", required=True, choices=workloads.NAMES)
    parser.add_argument("--threads", required=True, type=int)
    args = parser.parse_args()
    contender = contenders.load(args.contender)
    work = workloads.load(args.workload)
    warm = contender.make(work.options, work.full)
    for doc in work.docs:  # warm-up: imports, caches, allocator
        warm(doc)
    seconds = timed_run(contender, work, args.threads)
    size = sum(len(doc.encode("utf-8")) for doc in work.docs)
    print(json.dumps({
        "contender": contender.id,
        "version": contender.version,
        "workload": args.workload,
        "threads": args.threads,
        "docs": len(work.docs),
        "bytesPerThread": size,
        "seconds": seconds,
        "MBps": args.threads * size / 1e6 / seconds,
        "msPerDoc": seconds * 1000 / len(work.docs),
    }))


if __name__ == "__main__":
    main()
