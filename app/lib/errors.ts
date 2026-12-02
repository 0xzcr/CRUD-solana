import {
  isSolanaError,
  SOLANA_ERROR__INSTRUCTION_ERROR__CUSTOM,
} from "@solana/kit";
import {
  COUNTER_ERROR__MESSAGE_TOO_LONG,
  COUNTER_ERROR__TITLE_TOO_LONG,
} from "../generated/counter";

// The generated getCounterErrorMessage returns a placeholder in production builds,
// so the journal program's errors are spelled out here. The form counts characters
// but the program counts bytes, so emoji-heavy text can still hit these.
const PROGRAM_ERRORS: Record<number, string> = {
  [COUNTER_ERROR__TITLE_TOO_LONG]: "Title is longer than 32 bytes.",
  [COUNTER_ERROR__MESSAGE_TOO_LONG]: "Message is longer than 1000 bytes.",
};

export function parseTransactionError(err: unknown): string {
  if (err instanceof Error && err.message.includes("User rejected")) {
    return "Transaction was rejected by the wallet.";
  }

  if (
    isSolanaError(err, SOLANA_ERROR__INSTRUCTION_ERROR__CUSTOM) &&
    typeof err.context?.code === "number"
  ) {
    return (
      PROGRAM_ERRORS[err.context.code] ??
      `Program error (code ${err.context.code}).`
    );
  }

  const message = getDeepestMessage(err);
  return message.length > 200 ? `${message.slice(0, 200)}...` : message;
}

function getDeepestMessage(err: unknown): string {
  let deepest = err instanceof Error ? err.message : String(err);
  let current: unknown = err;

  while (current instanceof Error && current.cause) {
    current = current.cause;
    if (current instanceof Error) {
      deepest = current.message;
    }
  }

  return deepest;
}
