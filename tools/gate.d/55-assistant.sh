step "Assistant descriptions: an entry and a true example for each function, questions find them"
PYTHONPATH="$PWD/python" python3 tools/check_assistant.py pyrmathastroobs --self-test
PYTHONPATH="$PWD/python" python3 tools/check_assistant.py pyrmathastroobs
