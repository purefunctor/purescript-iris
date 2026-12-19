module Main (run) where

import Prelude

import Data.Either (Either(..))
import Effect (Effect)
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Fiber (Exit(..))
import Iris.Effect (None)
import Iris.Effect.Environment as Environment

type Report = String -> Effect Unit

foreign import setTimeout :: Int -> Effect Unit -> Effect Int

foreign import clearTimeout :: Int -> Effect Unit

say :: Report -> String -> Eff None String Unit
say report message = Eff.liftEffect (report message)

sleep :: Report -> String -> Int -> Eff None String Unit
sleep report label milliseconds = Eff.async \callback -> do
  identifier <- setTimeout milliseconds (callback (Right unit))
  pure (say report ("cancel " <> label) *> Eff.liftEffect (clearTimeout identifier))

describe :: Exit String Unit -> String
describe = case _ of
  Succeeded _ -> "succeeded"
  Failed error -> "failed " <> error
  Cancelled -> "cancelled"
  Died _ -> "died"

killed :: Report -> String -> Eff None String Unit -> Eff None String Unit
killed report label body = do
  fiber <- Eff.fork body
  Eff.kill fiber
  exit <- Eff.await fiber
  say report (label <> " " <> describe exit)

program :: Report -> Eff None String Unit
program report = do
  killed report "during acquire" do
    Eff.bracket (sleep report "acquire" 10 *> say report "acquired")
      (\_ -> say report "released")
      (\_ -> say report "used")
  killed report "during use" do
    Eff.bracket (say report "acquired")
      (\_ -> sleep report "release" 10 *> say report "released")
      (\_ -> sleep report "use" 1000 *> say report "used")
  killed report "with failing release" do
    Eff.bracket (pure unit)
      (\_ -> Eff.fail "release failure")
      (\_ -> sleep report "use" 1000)

run :: Report -> Effect Unit
run report = void do
  Eff.launch { onUncaught: \error -> report ("uncaught " <> error) } Environment.none (program report)
