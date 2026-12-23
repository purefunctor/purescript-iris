module Mismatch where

class C a

instance C Int

mismatch :: forall (t :: C Int => Type). t -> t
mismatch value = value
