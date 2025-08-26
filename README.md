## pkgquery
OpenBSD package searching tool

### Uses
```sh
# Initialize the package index and config
pkgquery init <OPENBSD_VERSION> <ARCH>

# Search for packages
pkgquery search git
```

Configuration and index data is stored in the `/home/<user>/.cache/pkgquery/`
directory.

Example configuration as follows:
```
OPENBSD_VERSION=7.7
OPENBSD_ARCH=amd64
```
Now run `pkgquery init` to initialize a CDN repository from
the list.
