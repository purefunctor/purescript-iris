module Main where

import Prim.TypeError (class Warn, Doc)

data Pair = Pair Int Int

warned :: forall @message. Warn message => Int
warned = 0

twice :: forall (@message :: Doc). Pair
twice = Pair (warned @message) (warned @message)

twiceWithGiven :: forall (@message :: Doc) (@given :: Doc). Warn given => Pair
twiceWithGiven = Pair (warned @message) (warned @message)
