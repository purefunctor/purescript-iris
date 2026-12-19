module Main (run) where

import Prelude

import Effect (Effect)
import Effect.Exception (message, throw)
import Iris.Effect (None)
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Fiber (Exit(..))

type Report = String -> Effect Unit

describe :: Exit String Int -> String
describe = case _ of
  Succeeded value -> "succeeded " <> show value
  Failed error -> "failed " <> error
  Died defect -> "died " <> message defect
  Cancelled -> "cancelled"

transaction :: Report -> Eff None String Unit -> Eff None String Int -> Eff None String Int
transaction report cleanup body = Eff.bracketExit (pure "tx") release (\_ -> body)
  where
  release resource exit = Eff.liftEffect (report (resource <> " " <> describe exit)) *> cleanup

run :: Report -> Effect Unit
run report = do
  let
    result exit = report ("result: " <> describe exit)
    check cleanup body = void (Eff.run (transaction report cleanup body) result)
    pending = Eff.async \_ -> pure (pure unit)
  check (pure unit) (pure 17)
  check (Eff.fail "commit failed") (pure 42)
  check (Eff.fail "rollback failed") (Eff.fail "body")
  check (Eff.liftEffect (throw "cleanup")) (Eff.fail "body")
  check (Eff.liftEffect (throw "cleanup")) (Eff.liftEffect (throw "body"))
  fiber <- Eff.run (transaction report (Eff.fail "rollback failed") pending) result
  void (Eff.run (Eff.kill fiber) (\_ -> pure unit))
