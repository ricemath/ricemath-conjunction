Implement the assigned CPAN loader and standalone distribution work packet.
Read repository rules and current Perl tests before changing the implementation.
Add failing Perl coverage, then implement discovery, metadata, and tarball checks.
Run focused Perl checks and the configured gate; record results and limitations here.
Found the loader in FFI.pm and checkout dependencies in all replay tests; will route discovery through the public module and skip fixture-only checks outside a checkout.
