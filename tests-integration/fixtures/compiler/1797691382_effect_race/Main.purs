module Main where

import Prelude

import Effect (Effect)
import Effect.Exception (message, throw)
import Iris.Effect (None)
import Iris.Effect.Concurrent as Concurrent
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Fiber (Exit(..), killFiber)
import Iris.Effect.Time as Time

type Report = String -> Effect Unit

type Action = Eff None String String

describe :: Exit String String -> String
describe = case _ of
  Succeeded value -> value
  Failed error -> "failed: " <> error
  Died defect -> "died: " <> message defect
  Cancelled -> "cancelled"

run :: Action -> Report -> Effect Unit
run action report = void $ Eff.run action (report <<< describe)

pending :: Report -> String -> Action
pending report label = Eff.finally (Time.sleep 0 *> Eff.liftEffect (report label)) do
  Eff.async \_ -> pure (Eff.liftEffect (report ("cancel " <> label)))

leftWins :: Report -> Effect Unit
leftWins report = run (Concurrent.race winner (pending report "right")) report
  where
  winner = "left" <$ Eff.fork (pending report "child")

rightWins :: Report -> Effect Unit
rightWins report = run (Concurrent.race (pending report "left") (Eff.fail "right")) report

defect :: Report -> Effect Unit
defect = run (Concurrent.race (Eff.liftEffect (throw "broken")) (pure "late"))

losingDefect :: Report -> Effect Unit
losingDefect = run (Concurrent.race (pure "first") (Eff.liftEffect (throw "late")))

cleanupDefect :: Report -> Effect Unit
cleanupDefect = run (Concurrent.race (pure "first") loser)
  where
  loser = Eff.finally (Eff.liftEffect (throw "cleanup")) ("late" <$ Time.sleep 60000)

cancelled :: Report -> Effect Unit
cancelled = run do
  fiber <- Eff.fork ("late" <$ Time.sleep 60000)
  Eff.kill fiber
  Concurrent.race (Eff.join fiber) ("late" <$ Time.sleep 60000)

interrupt :: Report -> Effect Unit
interrupt report = do
  let action = Concurrent.race (pending report "left") (pending report "right")
  fiber <- Eff.run action (report <<< describe)
  void $ killFiber fiber (report "done")
