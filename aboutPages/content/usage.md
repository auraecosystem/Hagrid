---
title: Usage
---

On this page, we collect information on how to use {{ brand() }} with different OpenPGP software products.
We are still in the process of adding more. If you are missing some, please write to us and we'll try to add it.

## {{ image(path="/img/koo.svg",alt="") }} Web Interface {#web}

The web interface on {{ brand() }} allows you to:

*   [Search](/) for keys manually, by fingerprint or email address.
*   [Upload](/upload) keys manually, and verify them after upload.
*   [Manage](/manage) your keys, and remove published identities.

## {{ image(path="/img/thunderbird.svg",alt="") }} Thunderbird {#thunderbird}

Thunderbird has native OpenPGP support since version 78, and uses {{ brand() }} by default.

## {{ image(path="/img/gpgtools.png",alt="") }} GPG Suite {#gpg-suite}

[GPG Suite](https://gpgtools.org/) for macOS uses {{ brand() }} by default since version 2019.1.

## {{ image(path="/img/openkeychain.svg",alt="") }} OpenKeychain {#openkeychain}

[OpenKeychain](https://www.openkeychain.org/) for Android uses {{ brand() }} by default since version 5.3.

*   Keys will be kept up to date automatically.
*   Keys can be discovered by email address.

Note that there is no built-in support for upload and email address verification so far.

## {{ image(path="/img/enigmail.svg",alt="") }} Enigmail {#enigmail}

[Enigmail](https://enigmail.net) is an OpenPGP plugin for [SeaMonkey project](https://www.seamonkey-project.org/) and  [Postbox](https://en.wikipedia.org/wiki/Postbox_(email_client)) (and formerly for Thunderbird).
It uses {{ brand() }} by default since version 2.0.12.

Full support is available since Enigmail 2.1:

*   Keys will be kept up to date automatically.
*   During key creation, you can upload and verify your key.
*   Keys can be discovered by email address.

## {{ image(path="/img/sequoia.jpeg",alt="") }} Sequoia-PGP sq {#sequoia}

[Sequoia-PGP](https://sequoia-pgp.org) `sq` uses {{ brand() }} by default since version 0.32.0. [Learn more](@/usage-sq.md)

## {{ image(path="/img/gnupg.svg",alt="") }} GnuPG {#gnupg}

[GnuPG](https://gnupg.org/) uses {{ brand() }} by default on many Linux distributions. [Learn more](@/usage-gnupg.md)

## WKD as a Service {#wkd-as-a-service}

{{ brand() }} can be used as a managed WKD service for any domain. [Learn more](@/usage-wkd.md)

## API

We offer an API for integrated support in OpenPGP applications. Check out our [API documentation](@/api.md).

## Others

Missing a guide for your favorite implementation? This site is a work-in-progress, and we are looking to improve it. Drop us a line at support at keys dot openpgp dot org if you want to help out!
