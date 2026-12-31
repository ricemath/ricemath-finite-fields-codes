step "Install text does not claim that a package is absent from a registry"
python3 -I tools/check_install_texts.py --self-test
python3 -I tools/check_install_texts.py
