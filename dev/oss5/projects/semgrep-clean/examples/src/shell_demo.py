# This file is a demo target for examples/rules/command-injection.yaml.
# Nothing here is run; the scanner only parses it.
import os
import subprocess


def run_release(tag):
    # avoid-shell and use-check-output both match on the line below.
    subprocess.call("git tag " + tag, shell=True)
    return subprocess.check_output("git log -1 --format=%H")


def build(os_env):
    os.system("make all")
    os.system("make install PREFIX=" + os_env["prefix"])


def audit(user_input):
    # eval() on anything a caller gives you is the classic finding.
    return eval(user_input)


def reads_only(user_input):
    return int(user_input)


SETTINGS = {
    "endpoint": "127.0.0.1:8080",
    "debug": False,
}
