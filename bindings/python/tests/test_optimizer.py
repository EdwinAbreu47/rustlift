import json
from rustlift import AdaptiveJsonOptimizer


def test_optimizer_selects_by_threshold_and_tracks_diagnostics() -> None:
    opt = AdaptiveJsonOptimizer(min_loads_bytes=100, min_dumps_items=5)

    small = '{"a": 1}'
    assert opt.loads(small) == {"a": 1}
    assert opt.fallback_calls == 1
    assert opt.rust_calls == 0

    large = json.dumps([{"id": i} for i in range(20)])
    assert len(opt.loads(large)) == 20
    assert opt.rust_calls == 1

    small_list = [1, 2]
    assert json.loads(opt.dumps(small_list)) == small_list
    assert opt.fallback_calls == 2

    large_list = list(range(10))
    assert json.loads(opt.dumps(large_list)) == large_list
    assert opt.rust_calls == 2

    diag = opt.get_diagnostics()
    assert diag["rust_calls"] == 2
    assert diag["fallback_calls"] == 2
