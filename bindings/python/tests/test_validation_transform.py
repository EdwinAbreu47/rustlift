import rustlift


def test_validation_batch_equivalence() -> None:
    schema = {
        "name": {"type": "str", "min_len": 3, "pattern": r"^[a-zA-Z0-9_]+$"},
        "age": {"type": "int", "min": 0, "max": 150},
        "active": {"type": "bool", "required": True},
    }
    records = [
        {"name": "alice_1", "age": 30, "active": True},
        {"name": "a!", "age": 200, "active": "yes"},
    ]
    results = rustlift.validation.validate_batch(records, schema)
    assert results[0] == []
    assert len(results[1]) == 4


def test_transform_pipeline_equivalence() -> None:
    records = [
        {"id": 2, "role": "eng", "score": 80.0},
        {"id": 1, "role": "eng", "score": 90.0},
        {"id": 1, "role": "sales", "score": 70.0},
    ]

    eng = rustlift.transform.filter_eq(records, "role", "eng")
    assert len(eng) == 2

    proj = rustlift.transform.project(eng, ["id", "score"])
    assert proj[0] == {"id": 2, "score": 80.0}

    sorted_recs = rustlift.transform.sort_by(records, "id")
    assert sorted_recs[0]["id"] == 1

    deduped = rustlift.transform.dedup_by(records, "id")
    assert len(deduped) == 2

    agg = rustlift.transform.aggregate(records, "score")
    assert agg["count"] == 3
    assert agg["sum"] == 240.0
    assert agg["avg"] == 80.0
