import test from "node:test";
import assert from "node:assert/strict";
import { registrationMessage } from "./passkey.js";

const err = (name) => Object.assign(new Error("x"), { name });

test("a key that cannot store a passkey says so", () => {
  const msg = "This key cannot store a passkey. Use a key or password manager that supports passkeys.";
  assert.equal(registrationMessage(err("ConstraintError")), msg);
  assert.equal(registrationMessage(err("NotSupportedError")), msg);
});

test("a refused or failed registration names the likely cause or asks to retry", () => {
  assert.match(registrationMessage(err("NotAllowedError")), /cannot store a passkey/);
  assert.equal(registrationMessage(err("AbortError")), "The passkey could not be added. Try again.");
  assert.equal(registrationMessage(undefined), "The passkey could not be added. Try again.");
});
