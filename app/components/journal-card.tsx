"use client";

import { useCallback, useState } from "react";
import { toast } from "sonner";
import { useWallet } from "../lib/wallet/context";
import { useSendTransaction } from "../lib/hooks/use-send-transaction";
import { useJournalEntry } from "../lib/hooks/use-journal-entry";
import { parseTransactionError } from "../lib/errors";
import { useCluster } from "./cluster-context";
import {
  getCreateEntryInstructionAsync,
  getDeleteEntryInstructionAsync,
  getUpdateEntryInstructionAsync,
} from "../generated/counter";

const TITLE_MAX = 32;
const MESSAGE_MAX = 1000;

export function JournalCard() {
  const { wallet, signer, status } = useWallet();
  const { send, isSending } = useSendTransaction();
  const { getExplorerUrl } = useCluster();

  const ownerAddress = wallet?.account.address;
  const { entry, isLoading, mutate } = useJournalEntry(ownerAddress);

  const [title, setTitle] = useState("");
  const [message, setMessage] = useState("");
  const [isEditing, setIsEditing] = useState(false);

  // When the entry goes away (deleted, or another wallet), clear the form. Done during
  // render rather than in an effect, React's pattern for resetting state when data changes.
  const [previousEntry, setPreviousEntry] = useState(entry);
  if (entry !== previousEntry) {
    setPreviousEntry(entry);
    if (!entry) {
      setTitle("");
      setMessage("");
      setIsEditing(false);
    }
  }

  // the form starts from the stored entry each time editing begins
  const startEditing = () => {
    if (entry) {
      setTitle(entry.data.title);
      setMessage(entry.data.message);
    }
    setIsEditing(true);
  };

  const showTxSuccess = useCallback(
    (label: string, signature: string) => {
      toast.success(`${label} confirmed!`, {
        description: (
          <a
            href={getExplorerUrl(`/tx/${signature}`)}
            target="_blank"
            rel="noopener noreferrer"
            className="underline"
          >
            View transaction
          </a>
        ),
      });
    },
    [getExplorerUrl]
  );

  const handleCreate = useCallback(async () => {
    if (!signer || !title.trim() || !message.trim()) return;

    try {
      const instruction = await getCreateEntryInstructionAsync({
        owner: signer,
        title: title.trim(),
        message: message.trim(),
      });
      const signature = await send({ instructions: [instruction] });
      await mutate();
      setIsEditing(false);
      showTxSuccess("Entry created", signature);
    } catch (err) {
      console.error("Create failed:", err);
      toast.error(parseTransactionError(err));
    }
  }, [signer, title, message, send, mutate, showTxSuccess]);

  const handleUpdate = useCallback(async () => {
    if (!signer || !title.trim() || !message.trim()) return;

    try {
      const instruction = await getUpdateEntryInstructionAsync({
        owner: signer,
        title: title.trim(),
        message: message.trim(),
      });
      const signature = await send({ instructions: [instruction] });
      await mutate();
      setIsEditing(false);
      showTxSuccess("Entry updated", signature);
    } catch (err) {
      console.error("Update failed:", err);
      toast.error(parseTransactionError(err));
    }
  }, [signer, title, message, send, mutate, showTxSuccess]);

  const handleDelete = useCallback(async () => {
    if (!signer) return;

    try {
      const instruction = await getDeleteEntryInstructionAsync({
        owner: signer,
      });
      const signature = await send({ instructions: [instruction] });
      await mutate();
      setTitle("");
      setMessage("");
      setIsEditing(false);
      showTxSuccess("Entry deleted", signature);
    } catch (err) {
      console.error("Delete failed:", err);
      toast.error(parseTransactionError(err));
    }
  }, [signer, send, mutate, showTxSuccess]);

  if (status !== "connected") {
    return (
      <section className="w-full space-y-4 rounded-2xl border border-border-low bg-card p-6 shadow-[0_20px_80px_-50px_rgba(0,0,0,0.35)]">
        <div className="space-y-1">
          <p className="text-lg font-semibold">Journal CRUD</p>
          <p className="text-sm text-muted">
            Connect your wallet to create, read, update, and delete your
            on-chain journal entry.
          </p>
        </div>
        <div className="rounded-lg bg-cream/50 p-4 text-center text-sm text-muted">
          Wallet not connected
        </div>
      </section>
    );
  }

  const hasEntry = entry != null;
  const formDisabled = isSending || isLoading;
  const canSubmit =
    title.trim().length > 0 &&
    title.trim().length <= TITLE_MAX &&
    message.trim().length > 0 &&
    message.trim().length <= MESSAGE_MAX;

  return (
    <section className="w-full space-y-4 rounded-2xl border border-border-low bg-card p-6 shadow-[0_20px_80px_-50px_rgba(0,0,0,0.35)]">
      <div className="flex items-start justify-between gap-4">
        <div className="space-y-1">
          <p className="text-lg font-semibold">Journal CRUD</p>
          <p className="text-sm text-muted">
            One journal entry per wallet, stored in a program-derived account on
            Solana.
          </p>
        </div>
        <span className="rounded-full bg-cream px-3 py-1 text-xs font-semibold uppercase tracking-wide text-foreground/80">
          {isLoading ? "Loading" : hasEntry ? "Has entry" : "No entry"}
        </span>
      </div>

      {hasEntry && !isEditing ? (
        <div className="space-y-4 rounded-xl border border-border-low bg-cream/30 p-4">
          <div>
            <p className="text-xs uppercase tracking-wide text-muted">Title</p>
            <p className="mt-1 text-xl font-semibold">{entry.data.title}</p>
          </div>
          <div>
            <p className="text-xs uppercase tracking-wide text-muted">
              Message
            </p>
            <p className="mt-1 whitespace-pre-wrap text-sm leading-relaxed text-foreground/80">
              {entry.data.message}
            </p>
          </div>
          {entry.address && (
            <p className="truncate font-mono text-xs text-muted">
              PDA: {entry.address}
            </p>
          )}
          <div className="flex flex-wrap gap-3 pt-1">
            <button
              onClick={startEditing}
              disabled={formDisabled}
              className="rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-foreground transition hover:bg-primary/90 disabled:opacity-50"
            >
              Edit
            </button>
            <button
              onClick={handleDelete}
              disabled={formDisabled}
              className="rounded-lg border border-border-low px-4 py-2 text-sm font-medium transition hover:bg-cream disabled:opacity-50"
            >
              {isSending ? "Confirming..." : "Delete"}
            </button>
          </div>
        </div>
      ) : (
        <div className="space-y-4">
          <div className="space-y-2">
            <label className="text-xs font-medium uppercase tracking-wide text-muted">
              Title
            </label>
            <input
              type="text"
              maxLength={TITLE_MAX}
              placeholder="My journal title"
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              disabled={formDisabled}
              className="w-full rounded-lg border border-border-low bg-card px-4 py-2.5 text-sm outline-none transition placeholder:text-muted focus:border-foreground/30 disabled:opacity-50"
            />
            <p className="text-xs text-muted">
              {title.length}/{TITLE_MAX} characters
            </p>
          </div>

          <div className="space-y-2">
            <label className="text-xs font-medium uppercase tracking-wide text-muted">
              Message
            </label>
            <textarea
              maxLength={MESSAGE_MAX}
              rows={6}
              placeholder="Write your journal entry..."
              value={message}
              onChange={(e) => setMessage(e.target.value)}
              disabled={formDisabled}
              className="w-full resize-y rounded-lg border border-border-low bg-card px-4 py-2.5 text-sm outline-none transition placeholder:text-muted focus:border-foreground/30 disabled:opacity-50"
            />
            <p className="text-xs text-muted">
              {message.length}/{MESSAGE_MAX} characters
            </p>
          </div>

          <div className="flex flex-wrap gap-3">
            {hasEntry ? (
              <>
                <button
                  onClick={handleUpdate}
                  disabled={formDisabled || !canSubmit}
                  className="rounded-lg bg-primary px-5 py-2.5 text-sm font-medium text-primary-foreground transition hover:bg-primary/90 disabled:opacity-50"
                >
                  {isSending ? "Confirming..." : "Save changes"}
                </button>
                <button
                  onClick={() => {
                    setTitle(entry.data.title);
                    setMessage(entry.data.message);
                    setIsEditing(false);
                  }}
                  disabled={formDisabled}
                  className="rounded-lg border border-border-low px-5 py-2.5 text-sm font-medium transition hover:bg-cream disabled:opacity-50"
                >
                  Cancel
                </button>
              </>
            ) : (
              <button
                onClick={handleCreate}
                disabled={formDisabled || !canSubmit}
                className="rounded-lg bg-primary px-5 py-2.5 text-sm font-medium text-primary-foreground transition hover:bg-primary/90 disabled:opacity-50"
              >
                {isSending ? "Confirming..." : "Create entry"}
              </button>
            )}
          </div>
        </div>
      )}
    </section>
  );
}
