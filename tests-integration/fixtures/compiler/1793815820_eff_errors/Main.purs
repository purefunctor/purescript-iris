module Main (run) where

import Prelude

import Data.Either (Either(..))
import Effect (Effect)
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect (None)
import Iris.Effect.Environment as Environment

type Report = String -> Effect Unit

newtype Code = Code Int

say :: forall error. Report -> String -> Eff None error Unit
say report message = Eff.liftEffect (report message)

describe :: Either String Int -> String
describe = case _ of
  Left error -> "left " <> error
  Right value -> "right " <> show value

program :: Report -> Eff None Code Unit
program report = do
  recovered <- Eff.catch (say report "before fail" *> Eff.fail "boom" *> say report "after fail" *> pure 0) \error -> do
    say report ("caught " <> error)
    pure 7
  say report ("recovered " <> show recovered)
  mapped <- Eff.attempt (Eff.mapError (\error -> "mapped " <> error) (Eff.fail "inner" :: Eff None String Int))
  say report (describe mapped)
  rethrown <- Eff.attempt (Eff.catch (Eff.fail "first") \error -> Eff.fail ("handled " <> error))
  say report (describe rethrown)
  succeeded <- Eff.attempt (pure 3)
  say report (describe succeeded)
  Eff.mapError Code (Eff.fail 42 :: Eff None Int Unit)
  say report "after uncaught"

run :: Report -> Effect Unit
run report = void do
  Eff.launch { onUncaught: \(Code code) -> report ("uncaught " <> show code) } Environment.none (program report)
