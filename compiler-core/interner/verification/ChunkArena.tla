----------------------------- MODULE ChunkArena -----------------------------
EXTENDS Naturals, FiniteSets

CONSTANT Mutant
Workers == 1..2
Chunk == 2
Limit == 5
Slots == 0..(Limit - 1)

VARIABLES frontier, cursor, observed, phase, slot, claims, written, active,
          released, returned, counts
vars == <<frontier, cursor, observed, phase, slot, claims, written, active,
          released, returned, counts>>

Init == /\ frontier = 0
        /\ cursor = [w \in Workers |-> 0]
        /\ observed = cursor /\ slot = cursor /\ counts = cursor
        /\ phase = [w \in Workers |-> "next"]
        /\ claims = {} /\ written = {} /\ active = {} /\ released = {}
        /\ returned = {}

Claim(w, i) ==
    /\ claims' = claims \cup {<<w, counts[w], i>>}
    /\ cursor' = [cursor EXCEPT ![w] = i + 1]
    /\ slot' = [slot EXCEPT ![w] = i]
    /\ phase' = [phase EXCEPT ![w] = "write"]

NextSlot(w) ==
    /\ phase[w] = "next"
    /\ IF cursor[w] % Chunk = 0
       THEN /\ phase' = [phase EXCEPT ![w] = "reserve"]
            /\ observed' = [observed EXCEPT ![w] = frontier]
            /\ UNCHANGED <<cursor, slot, claims>>
       ELSE IF cursor[w] >= Limit
            THEN /\ phase' = [phase EXCEPT ![w] = "full"]
                 /\ UNCHANGED <<cursor, slot, observed, claims>>
            ELSE /\ Claim(w, cursor[w])
                 /\ UNCHANGED observed
    /\ UNCHANGED <<frontier, written, active, released, returned, counts>>

Reserve(w) ==
    /\ phase[w] = "reserve"
    /\ LET start == IF Mutant = "stale_reserve" THEN observed[w] ELSE frontier
       IN IF start >= Limit
          THEN /\ phase' = [phase EXCEPT ![w] = "full"]
               /\ UNCHANGED <<frontier, cursor, slot, claims>>
          ELSE /\ Claim(w, start)
               /\ frontier' = IF start + Chunk <= Limit THEN start + Chunk ELSE Limit
    /\ UNCHANGED <<observed, written, active, released, returned, counts>>

Write(w) ==
    /\ phase[w] = "write"
    /\ written' = written \cup {slot[w]}
    /\ phase' = [phase EXCEPT ![w] = "publish"]
    /\ UNCHANGED <<frontier, cursor, observed, slot, claims, active, released, returned, counts>>

Publish(w) ==
    /\ phase[w] = "publish" \/ (Mutant = "early_publish" /\ phase[w] = "write")
    /\ active' = active \cup {slot[w]}
    /\ released' = IF Mutant = "relaxed_publish" THEN released ELSE released \cup {slot[w]}
    /\ phase' = [phase EXCEPT ![w] = "return"]
    /\ UNCHANGED <<frontier, cursor, observed, slot, claims, written, returned, counts>>

Return(w) ==
    /\ phase[w] = "return"
    /\ returned' = returned \cup {<<w, counts[w], slot[w]>>}
    /\ counts' = [counts EXCEPT ![w] = @ + (IF Mutant = "count_chunk" THEN Chunk ELSE 1)]
    /\ phase' = [phase EXCEPT ![w] = "next"]
    /\ UNCHANGED <<frontier, cursor, observed, slot, claims, written, active, released>>

Next == (\E w \in Workers : NextSlot(w) \/ Reserve(w) \/ Write(w) \/ Publish(w) \/ Return(w))
        \/ ((\A w \in Workers : phase[w] = "full") /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars

UniqueClaims == \A a, b \in claims : a[3] = b[3] => a = b
ClaimsInBounds == \A claim \in claims : claim[3] \in Slots
ReadersSeeWrites == active \subseteq (written \cap released)
CountsExcludeHoles == /\ \A w \in Workers : counts[w] = Cardinality({r \in returned : r[1] = w})
                      /\ \A r \in returned : r[3] \in active
=============================================================================
