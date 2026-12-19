module Main (run) where

import Prelude

import Effect (Effect)
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect (None)
import Iris.Effect.Environment as Environment

type Report = String -> Effect Unit

nestedForks :: Int -> Eff None String Int
nestedForks depth = do
  value <- pure depth
  if value == 0 then pure 719
  else do
    child <- Eff.fork (nestedForks (value - 1))
    Eff.join child

countdown :: Int -> Eff None String Int
countdown remaining =
  if remaining == 0 then pure 0
  else do
    value <- pure remaining
    next <- countdown (value - 1)
    pure (next + 1)

program :: Report -> Eff None String Unit
program report = do
  forked <- nestedForks 10000
  Eff.liftEffect (report ("nested forks " <> show forked))
  counted <- countdown 100000
  Eff.liftEffect (report ("binds " <> show counted))

run :: Report -> Effect Unit
run report = void do
  Eff.launch { onUncaught: \error -> report ("uncaught " <> error) } Environment.none (program report)
