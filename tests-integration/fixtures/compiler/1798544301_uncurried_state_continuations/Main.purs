-- @inline Main.state always
-- @inline Main.resume always
-- @inline Main.advance always
-- @inline Main.read always
-- @inline Main.write arity=1
module Main where

import Prelude

import Data.Function.Uncurried (Fn2, mkFn2, runFn2)

newtype State a = State (forall r. Fn2 (Fn2 Int a r) Int r)

state :: forall a. (forall r. (Int -> a -> r) -> Int -> r) -> State a
state action = State (mkFn2 \done s -> action (runFn2 done) s)

resume :: forall a r. State a -> (Int -> a -> r) -> Int -> r
resume (State action) done s = runFn2 action (mkFn2 done) s

step :: forall a b. State a -> (a -> State b) -> State b
step first next = state \done s ->
  resume first (\s1 a -> resume (next a) done s1) s

advance :: State Unit
advance = step read \before ->
  step (write (before + 1)) \_ ->
    step read \after -> write (after + 2)

read :: State Int
read = state \done s -> done s s

write :: Int -> State Unit
write n = state \done _ -> done n unit
