---
title: Usage - GnuPG
---

To configure [GnuPG](https://gnupg.org) to use {{ brand() }} as keyserver, add this line to your gpg.conf file:

> keyserver hkps://keys.openpgp.org

## Retrieving keys {#gnupg-retrieve}

*   To locate the key of a user, by email address:

    > gpg --auto-key-locate keyserver --locate-keys user@example.net

*   To refresh all your keys (e.g. new revocation certificates and subkeys):

    > gpg --refresh-keys


## Uploading your key {#gnupg-upload}

Keys can be uploaded with GnuPG's --send-keys command, but identity information can't be verified that way to make the key searchable by email address ([what does this mean?](@/_index.md)).

*   You can try this shortcut for uploading your key, which outputs a direct link to the verification page:

    > gpg --export your\_address@example.net | curl -T - https://keys.openpgp.org

*   Alternatively, you can export them to a file and select that file in the [upload](/upload) page:

    > gpg --export your\_address@example.net > my\_key.pub


## Troubleshooting {#gnupg-troubleshooting}

*   Some old \~/gnupg/dirmngr.conf files contain a line like this:

    > hkp-cacert ~/.gnupg/sks-keyservers.netCA.pem

    This configuration is no longer necessary, but prevents regular certificates from working. It is recommended to simply remove this line from the configuration.

*   While refreshing keys, you may see errors like the following:

    > gpg: key A2604867523C7ED8: no user ID

    This is a [known problem in GnuPG](https://dev.gnupg.org/T4393). We are working with the GnuPG team to resolve this issue.

## Usage via Tor {#gnupg-tor}

For users who want to be extra careful, {{ brand() }} can be reached anonymously as an [onion service](https://support.torproject.org/onionservices/#onionservices-2). If you have [Tor](https://www.torproject.org/) installed, use the following configuration:

> keyserver hkp://zkaan2xfbuxia2wpf7ofnkbz6r5zdbbvxbunvp5g2iebopbfc4iqmbad.onion
