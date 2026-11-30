------------------------------ MODULE TypePages ------------------------------
EXTENDS Naturals, Sequences

CONSTANT Mutant
Threads == 1..2
Width == 2
Pages == 1..4
Encode(page, slot) == page * Width + slot

VARIABLES nextPage, writers, values, flags, released, results
vars == <<nextPage, writers, values, flags, released, results>>

Init == /\ nextPage = 1
        /\ writers = [t \in Threads |-> [pc |-> "ready", page |-> 0, slot |-> 0, capacity |-> 0, writes |-> 0]]
        /\ values = [p \in Pages |-> [s \in 0..1 |-> 0]]
        /\ flags = values
        /\ released = {}
        /\ results = {}

Node(t) == 3 * t + writers[t].writes
Flag(node) == node % 2
FlagWord(node) == (IF Mutant = "omit_marker" THEN 0 ELSE 2) + Flag(node)

Reserve(t) ==
    LET w == writers[t] IN
    /\ w.pc = "ready" /\ w.writes < 3 /\ w.slot = w.capacity
    /\ writers' = [writers EXCEPT ![t].page = nextPage, ![t].slot = 0,
                       ![t].capacity = IF w.capacity = 0 THEN 1 ELSE Width]
    /\ nextPage' = IF Mutant = "reuse_page" THEN nextPage ELSE nextPage + 1
    /\ UNCHANGED <<values, flags, released, results>>

Write(t) ==
    LET w == writers[t] IN
    /\ w.pc = "ready" /\ w.writes < 3 /\ w.slot < w.capacity
    /\ values' = [values EXCEPT ![w.page][w.slot] = Node(t)]
    /\ writers' = [writers EXCEPT ![t].pc = "publish"]
    /\ UNCHANGED <<nextPage, flags, released, results>>

Publish(t) ==
    LET w == writers[t] IN
    /\ w.pc = "publish"
    /\ flags' = IF Mutant = "expose_capacity"
                THEN [flags EXCEPT ![w.page] = [s \in 0..1 |-> FlagWord(Node(t))]]
                ELSE [flags EXCEPT ![w.page][IF Mutant = "wrong_column" THEN 0 ELSE w.slot] = FlagWord(Node(t))]
    /\ released' = IF Mutant = "relaxed_publish" THEN released ELSE released \cup {<<w.page, w.slot>>}
    /\ results' = results \cup {<<Encode(w.page, IF Mutant = "wrong_slot" THEN 0 ELSE w.slot), Node(t)>>}
    /\ writers' = [writers EXCEPT ![t].pc = "ready", ![t].writes = @ + 1, ![t].slot = @ + 1]
    /\ UNCHANGED <<nextPage, values>>

Next == (\E t \in Threads : Reserve(t) \/ Write(t) \/ Publish(t))
        \/ ((\A t \in Threads : writers[t].writes = 3) /\ UNCHANGED vars)
Spec == Init /\ [][Next]_vars

ReadsHavePublication == \A p \in Pages : \A s \in 0..(Width - 1) :
    (p < nextPage /\ (flags[p][s] # 0 \/ Mutant = "skip_slot_check")) =>
        <<p, s>> \in (IF Mutant = "relaxed_read" THEN {} ELSE released)
PublishedPrefix == \A p \in Pages : \A slot \in 0..(Width - 1) : flags[p][slot] # 0 =>
                     /\ \A prior \in 0..slot : flags[p][prior] # 0 /\ values[p][prior] # 0
                     /\ flags[p][slot] % 2 = Flag(values[p][slot])
IdsAddressBothColumns == \A r \in results : LET p == r[1] \div Width
                                                slot == r[1] % Width
                                            IN flags[p][slot] # 0 /\ values[p][slot] = r[2]
                                               /\ flags[p][slot] % 2 = Flag(r[2])
=============================================================================
