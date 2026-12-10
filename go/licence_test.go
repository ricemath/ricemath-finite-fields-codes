package finitefieldscodes

import (
	"bytes"
	"io/fs"
	"os"
	"testing"
)

var licenceNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenceFilesPresent checks that each licence file is in the module folder and not empty.
func TestLicenceFilesPresent(t *testing.T) {
	for _, name := range licenceNames {
		data, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: missing in the module folder: %v", name, err)
			continue
		}
		if len(data) == 0 {
			t.Errorf("%s: empty", name)
		}
	}
}

// TestLicenceFilesEqualRoot checks that each copy equals the root file. It skips outside a clone.
func TestLicenceFilesEqualRoot(t *testing.T) {
	for _, name := range licenceNames {
		root := repoFile(t, name)
		data, err := fs.ReadFile(os.DirFS("."), name)
		if err != nil {
			t.Errorf("%s: missing in the module folder: %v", name, err)
			continue
		}
		if !bytes.Equal(root, data) {
			t.Errorf("%s: differs from the root file", name)
		}
	}
}
