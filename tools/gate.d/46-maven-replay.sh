step "Maven: replay arguments match the gate and unsupported Java functions fail clearly"
python3 -I tools/check_maven_replay.py --self-test --replay
