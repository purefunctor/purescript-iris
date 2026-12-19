module Main (run, launchDefect) where

import Prelude

import Data.Either (Either(..))
import Effect (Effect)
import Effect.Exception (message)
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Fiber (Exit(..))
import Iris.Effect (None)
import Iris.Effect.Environment as Environment

type Report = String -> Effect Unit

foreign import boom :: String -> Effect Unit

foreign import throwNull :: Effect Unit

foreign import throwHostile :: Effect Unit

foreign import setTimeout :: Int -> Effect Unit -> Effect Int

foreign import clearTimeout :: Int -> Effect Unit

delay :: Int -> Eff None String Unit
delay milliseconds = Eff.async \callback -> do
  identifier <- setTimeout milliseconds (callback (Right unit))
  pure (Eff.liftEffect (clearTimeout identifier))

describe :: forall value. Exit String value -> String
describe = case _ of
  Succeeded _ -> "succeeded"
  Failed error -> "failed " <> error
  Cancelled -> "cancelled"
  Died defect -> "died " <> message defect

outcome :: forall value. Report -> String -> Eff None String value -> Eff None String Unit
outcome report label program = do
  fiber <- Eff.fork program
  exit <- Eff.await fiber
  Eff.liftEffect (report (label <> ": " <> describe exit))

program :: Report -> Eff None String Unit
program report = do
  dying <- Eff.fork (Eff.finally (say "released") (Eff.liftEffect (boom "boom")))
  other <- Eff.fork (delay 10 *> say "sibling completed")
  outcome report "await" (Eff.join dying)
  _ <- Eff.await other
  outcome report "attempt" (Eff.attempt (Eff.join dying))
  outcome report "cleanup over typed" (Eff.finally (Eff.liftEffect (boom "cleanup")) (Eff.fail "typed"))
  outcome report "body over cleanup" (Eff.finally (Eff.liftEffect (boom "cleanup")) (Eff.liftEffect (boom "body")))
  killed <- Eff.fork (Eff.finally (Eff.liftEffect (boom "finalizer")) (delay 1000))
  Eff.kill killed
  killedExit <- Eff.await killed
  say ("kill with failing finalizer: " <> describe killedExit)
  outcome report "null" (Eff.liftEffect throwNull)
  outcome report "hostile" (Eff.liftEffect throwHostile)
  say "parent continues"
  where
  say message = Eff.liftEffect (report message)

run :: Report -> Effect Unit
run report = void do
  Eff.launch { onUncaught: \error -> report ("uncaught " <> error) } Environment.none (program report)

launchDefect :: Report -> Effect Unit
launchDefect report = void do
  Eff.launch { onUncaught: \error -> report ("uncaught " <> error) } Environment.none (Eff.liftEffect (boom "root"))
