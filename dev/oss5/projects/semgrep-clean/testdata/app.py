import subprocess


def run_user(cmd):
    subprocess.call(cmd, shell=True)


def guard(value):
    assert value > 0
    return value


HOST = "127.0.0.1"


def dangerous(request):
    return eval(request)


def safe(request):
    return int(request)
