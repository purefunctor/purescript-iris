module Main where

import Prelude

import Data.Array (range)
import Data.Either (either)
import Data.Foldable (for_)
import Data.Maybe (Maybe(..))
import Data.Tuple (Tuple(..), fst, snd)
import Effect (Effect)
import Effect.Aff (Aff, Milliseconds(..), delay, forkAff, joinFiber, killFiber, launchAff_, try)
import Effect.Class (liftEffect)
import Effect.Console (log)
import Effect.Exception (error, message)
import Effect.Ref as Ref

say :: String -> Aff Unit
say = liftEffect <<< log

spin :: Int -> Int -> Int
spin total remaining
  | remaining == 0 = total
  | otherwise = spin ((total * 31 + remaining) `mod` 1000003) (remaining - 1)

main :: Effect Unit
main = launchAff_ do
  ref <- liftEffect (Ref.new Nothing)
  parent <- forkAff do
    delay (Milliseconds 1.0)
    _ <- forkAff do
      found <- liftEffect (Ref.read ref)
      for_ found (killFiber (error "killed by its child"))
      say "child finished killing its parent"
    say "parent continued after fork"
  liftEffect (Ref.write (Just parent) ref)
  result <- try (joinFiber parent)
  say ("parent: " <> either message (const "completed") result)
  delay (Milliseconds 5.0)
  let pairs = map (\i -> Tuple i (i * 2)) (range 1 20000)
  say (show (map (\p -> fst p + snd p) pairs == map (_ * 3) (range 1 20000)))

  fractional <- forkAff (delay (Milliseconds 1.5) *> say "1.5 ms")
  whole <- forkAff (delay (Milliseconds 1.0) *> say "1 ms")
  joinFiber fractional *> joinFiber whole

  early <- forkAff (delay (Milliseconds 5.0) *> say "5 ms timer, started first")
  say ("busy " <> show (spin 0 100000000))
  late <- forkAff (delay (Milliseconds 1.0) *> say "1 ms timer, started after busy work")
  joinFiber late *> joinFiber early
