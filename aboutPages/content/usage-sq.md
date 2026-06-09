---
title: Usage - Sequoia-PGP sq
---

## Retrieving keys {#sequoia-retrieve}

*   To locate the key of a user, by email address:

    > sq network search user@example.net

*   To refresh all your keys (e.g. new revocation certificates and subkeys):

    > sq network search --all

## Uploading your key {#sequoia-upload}

Keys can be uploaded with the `sq network keyserver publish`
command, but identity information can't be verified that way to make
the key searchable by email address ([what does this mean?](@/_index.md)).

*   You can try this shortcut for uploading your key, which outputs
    a direct link to the verification page:

    > sq cert export --cert-email your\_address@example.net | curl -T - https://keys.openpgp.org

*   Alternatively, you can export them to a file and select that file in the
    [upload](/upload) page:

    > sq cert export --cert-email your\_address@example.net --output my\_key.pub

## Usage via Tor {#sequoia-tor}

For users who want to be extra careful, {{ brand() }} can be reached
anonymously as an
[onion service](https://support.torproject.org/onionservices/#onionservices-2).
If you have [Tor](https://www.torproject.org/) installed,
use the following server either in the configuration or with a `--server`
option:

> hkp://zkaan2xfbuxia2wpf7ofnkbz6r5zdbbvxbunvp5g2iebopbfc4iqmbad.onion
