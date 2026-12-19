def test_print():
    process = Process([], value=42)
    output = [7]
    serve(process, ("print", 0), 10, output)
    check_equal("the output after print", output, [7, 42])
    check_equal("the state after print", process.state, "ready")


def test_sleep():
    process = Process([])
    serve(process, ("sleep", 3), 10, [])
    check_equal("the state after sleep", process.state, "sleeping")
    check_equal("wake_at after sleep 3 at the time 10", process.wake_at, 13)


def test_exit():
    process = Process([])
    serve(process, ("exit", 0), 10, [])
    check_equal("the state after exit", process.state, "ended")
