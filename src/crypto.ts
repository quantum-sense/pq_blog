import init, {
  generate_keypair,
  encrypt_post,
  decrypt_post,
  container_header_size,
} from "../wasm/pkg/blog_crypto";

let readyPromise: Promise<any> | null = null;

/** Initialize the wasm module once; every call awaits this first. */
function ready() {
  if (!readyPromise) {
    readyPromise = init();
  }
  return readyPromise;
}

export async function wasmGenerateKeypair() {
  await ready();
  return generate_keypair(); // { secret_key, public_key } (hex strings)
}

export async function wasmEncryptPost(publicKeyHex: string, payload: string) {
  await ready();
  return encrypt_post(publicKeyHex, payload); // Uint8Array
}

export async function wasmDecryptPost(secretKeyHex: string, bytes: Uint8Array) {
  await ready();
  return decrypt_post(secretKeyHex, bytes); // string
}

export async function wasmHeaderSize() {
  await ready();
  return container_header_size();
}

(window as any).things = {
  wasmEncryptPost,
  wasmDecryptPost,
  wasmHeaderSize,
};
