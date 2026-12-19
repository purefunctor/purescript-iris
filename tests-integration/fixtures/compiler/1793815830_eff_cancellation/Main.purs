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

sleep :: Report -> Int -> Eff None String Unit
sleep report milliseconds = Eff.async \callback -> do
  identifier <- setTimeout milliseconds (callback (Right unit))
  pure (say report "canceler" *> Eff.liftEffect (clearTimeout identifier))

describe :: Exit String Unit -> String
describe = case _ of
  Succeeded _ -> "succeeded"
  Failed error -> "failed " <> error
  Cancelled -> "cancelled"
  Died _ -> "died"

program :: Report -> Eff None String Unit
program report = do
  sleeping <- Eff.fork (sleep report 1000 *> say report "woke")
  say report "forked"
  Eff.kill sleeping
  say report "killed"
  sleepingExit <- Eff.await sleeping
  say report ("sleeping " <> describe sleepingExit)
  finished <- Eff.fork (pure unit)
  _ <- Eff.await finished
  Eff.kill finished
  finishedExit <- Eff.await finished
  say report ("finished " <> describe finishedExit)
  sleep report 20
  say report "done"

run :: Report -> Effect Unit
run report = void do
  Eff.launch { onUncaught: \error -> report ("uncaught " <> error) } Environment.none (program report)
