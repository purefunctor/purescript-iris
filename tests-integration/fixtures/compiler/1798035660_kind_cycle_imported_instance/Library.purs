module Library where

class C :: K Int -> Constraint
class C a

data K a = K (forall (x :: K Int). C x => Int)
