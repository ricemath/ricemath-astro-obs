step "workflow YAML is valid and steps use exactly one of run and uses"
python3 -I tools/check_workflow_yaml.py --self-test
python3 -I tools/check_workflow_yaml.py
