---------------------------- MODULE TreeInterner ----------------------------
EXTENDS Naturals, Sequences

CONSTANT Mutant

Threads == 1..2
Values == 1..5
Child(value) == CASE value = 1 -> 0 [] value = 5 -> 2 [] OTHER -> 1

VARIABLES arena, links, table, workers, correct
vars == <<arena, links, table, workers, correct>>

Idle == [value |-> 0, cursor |-> 0, remaining |-> 0, phase |-> "read"]
Init == /\ arena = <<1>>
        /\ links = <<0>>
        /\ table = {1}
        /\ workers = [t \in Threads |-> Idle]
        /\ correct = TRUE

Start(t, value) ==
    LET owners == {id \in DOMAIN arena : arena[id] = Child(value)}
    IN /\ workers[t] = Idle
       /\ Child(value) = 0 \/ owners # {}
       /\ workers' = [workers EXCEPT ![t] =
              [value |-> value, cursor |-> IF owners = {} THEN 0 ELSE CHOOSE id \in owners : TRUE,
               remaining |-> 2, phase |-> "read"]]
       /\ UNCHANGED <<arena, links, table, correct>>

Finish(t, value) == /\ workers' = [workers EXCEPT ![t] = Idle]
                    /\ correct' = (correct /\ value = workers[t].value)

Follow(t) ==
    LET w == workers[t]
        next == links[w.cursor]
    IN /\ w.cursor # 0 /\ w.remaining # 0
       /\ w.phase # "claimed" /\ next # 1
       /\ IF next = 0 /\ w.phase = "read"
          THEN /\ workers' = [workers EXCEPT ![t].phase = "vacant"]
               /\ UNCHANGED <<arena, links, table, correct>>
          ELSE IF next = 0 \/ (w.phase = "vacant" /\ Mutant = "skip_recheck")
          THEN /\ links' = [links EXCEPT ![w.cursor] = 1]
               /\ workers' = [workers EXCEPT ![t].phase = "claimed"]
               /\ UNCHANGED <<arena, table, correct>>
          ELSE IF arena[next] = w.value \/ Mutant = "trust_link"
          THEN /\ Finish(t, arena[next])
               /\ UNCHANGED <<arena, links, table>>
          ELSE /\ workers' = [workers EXCEPT ![t] = [w EXCEPT !.cursor = next,
                                   !.remaining = @ - 1, !.phase = "read"]]
               /\ UNCHANGED <<arena, links, table, correct>>

Publish(t) ==
    LET w == workers[t]
    IN /\ w.phase = "claimed"
       /\ arena' = Append(arena, w.value)
       /\ links' = Append([links EXCEPT ![w.cursor] = Len(arena')], 0)
       /\ Finish(t, w.value)
       /\ UNCHANGED table

Abandon(t) ==
    LET w == workers[t]
    IN /\ w.phase = "claimed"
       /\ links' = IF Mutant = "leak_claim" THEN links ELSE [links EXCEPT ![w.cursor] = 0]
       /\ workers' = [workers EXCEPT ![t] = Idle]
       /\ UNCHANGED <<arena, table, correct>>

Fallback(t) ==
    LET w == workers[t]
    IN /\ w.value # 0 /\ (w.cursor = 0 \/ w.remaining = 0)
       /\ IF \E id \in table : arena[id] = w.value
          THEN UNCHANGED <<arena, links, table>>
          ELSE /\ arena' = Append(arena, w.value)
               /\ links' = Append(links, 0)
               /\ table' = table \cup {Len(arena')}
       /\ Finish(t, w.value)

Next == \E t \in Threads : (\E value \in Values : Start(t, value)) \/ Follow(t) \/ Publish(t) \/ Abandon(t) \/ Fallback(t)
Spec == Init /\ [][Next]_vars
Canonical == \A i, j \in DOMAIN arena : arena[i] = arena[j] => i = j
ReturnsOwnValue == correct
ClaimsHaveOwners == \A i \in DOMAIN links : links[i] = 1 => \E t \in Threads : workers[t].cursor = i /\ workers[t].phase = "claimed"
=============================================================================
