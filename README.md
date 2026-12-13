# Post-Quantum blog
The blog I'll be posting things inside of.

It's post-quantum since I use X-Wing for the KEM.

Though, this is a static website, so yes, the private key is present in the config file.

## How do I use this for myself?

`bun i`, `bun dev`, go in the editor(`/#/editor` or just click on the little tab), generate a keypair, grab the secret key, replace the one in `config.ts` with yours, then write a little post, click on `Add to index`, download the post's `.bin` file and put it in `public`, then finally replace the contents of `public/posts.json` with your new `Index JSON`.

