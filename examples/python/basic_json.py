"""Basic example of using RustLift JSON engine from Python."""

import rustlift


def main() -> None:
    payload = '{"project": "RustLift", "phase": 1, "active": true, "tags": ["rust", "python"]}'
    parsed = rustlift.json.loads(payload)
    print("Parsed:", parsed)

    serialized = rustlift.json.dumps(parsed)
    print("Serialized:", serialized)

    batch_inputs = ['{"id": 1}', '{"id": 2}', '{"id": 3}']
    batch_parsed = rustlift.json.loads_batch(batch_inputs)
    print("Batch parsed:", batch_parsed)


if __name__ == "__main__":
    main()
