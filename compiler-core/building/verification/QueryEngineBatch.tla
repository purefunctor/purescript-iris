------------------------- MODULE QueryEngineBatch --------------------------
EXTENDS QueryEngine

VARIABLE pins

batchVars == <<vars, pins>>

Open(s) == /\ pins[s] = NoSnapshot
           /\ pins' = [pins EXCEPT ![s] = revision]
           /\ UNCHANGED vars

Close(s) == /\ pins[s] # NoSnapshot
            /\ ~alive[s]
            /\ pins' = [pins EXCEPT ![s] = NoSnapshot]
            /\ UNCHANGED vars

BatchNext ==
    \/ \E s \in Snapshots : Open(s) \/ Close(s)
    \/ /\ UNCHANGED pins
       /\ \/ \E s \in Snapshots :
                /\ pins[s] # NoSnapshot
                /\ (TakeSnapshot(s) \/ ThreadStep(s) \/ ComputePanics(s))
          \/ RequestWrite
          \/ /\ ((\A s \in Snapshots : pins[s] = NoSnapshot) \/ Mutation = "WriterIgnoresIdleBatch")
             /\ (CommitWrite \/ CancelWithoutWrite)

BatchSpec == /\ Init
             /\ pins = [s \in Snapshots |-> NoSnapshot]
             /\ [][BatchNext]_batchVars
             /\ \A s \in Snapshots : WF_batchVars(ThreadStep(s) /\ UNCHANGED pins)

BatchRevisionIsPinned == \A s \in Snapshots : pins[s] = NoSnapshot \/ pins[s] = revision

=============================================================================
