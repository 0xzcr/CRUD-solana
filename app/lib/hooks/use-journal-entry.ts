"use client";

import useSWR from "swr";
import { type Address } from "@solana/kit";
import { useCluster } from "../../components/cluster-context";
import { useSolanaClient } from "../solana-client-context";
import {
  fetchMaybeJournalEntryState,
  type JournalEntryState,
} from "../../generated/counter";
import { findJournalEntryPda } from "../../generated/counter";

export type JournalEntryData = {
  address: Address;
  data: JournalEntryState;
};

export function useJournalEntry(ownerAddress?: Address) {
  const { cluster } = useCluster();
  const client = useSolanaClient();

  const { data, isLoading, error, mutate } = useSWR(
    ownerAddress ? (["journal-entry", cluster, ownerAddress] as const) : null,
    async ([, , owner]) => {
      const [pda] = await findJournalEntryPda({ owner });
      const account = await fetchMaybeJournalEntryState(client.rpc, pda);

      if (!account.exists) {
        return null;
      }

      return {
        address: pda,
        data: account.data,
      } satisfies JournalEntryData;
    },
    { revalidateOnFocus: true }
  );

  return {
    entry: data ?? null,
    isLoading,
    error,
    mutate,
  };
}
