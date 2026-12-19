module Main (run) where

import Prelude

import Data.Maybe (Maybe(..))
import Effect (Effect)
import Iris.Effect (None)
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Fiber (Exit(..))

type Report = String -> Effect Unit

guardThenFail :: Eff None String Int -> Eff None String String
guardThenFail action = do
  value <- action
  case value of
    n | n > 10 -> pure "big"
    _ -> Eff.fail "small"

guardThenJust :: Eff None String (Maybe Int) -> Eff None String String
guardThenJust action = do
  prior <- action
  case prior of
    Just hold | hold == 1 -> pure "same"
    Just _ -> pure "conflict"
    Nothing -> Eff.liftEffect (pure "missing")

guardThenContinue :: Eff None String Int -> Eff None String String
guardThenContinue action = do
  label <- do
    value <- action
    let
      size
        | value > 10 = "big"
        | otherwise = "small"
    case value of
      0 -> Eff.fail "zero"
      n | n > 10 -> pure (size <> "!")
      _ -> pure (size <> ".")
  pure ("size: " <> label)

describe :: Exit String String -> String
describe = case _ of
  Succeeded value -> "succeeded " <> value
  Failed error -> "failed " <> error
  Cancelled -> "cancelled"
  Died _ -> "died"

run :: Report -> Effect Unit
run report = do
  check (guardThenFail (Eff.liftEffect (pure 30)))
  check (guardThenFail (Eff.liftEffect (pure 3)))
  check (guardThenJust (Eff.liftEffect (pure (Just 1))))
  check (guardThenJust (Eff.liftEffect (pure (Just 2))))
  check (guardThenJust (Eff.liftEffect (pure Nothing)))
  check (guardThenContinue (Eff.liftEffect (pure 30)))
  check (guardThenContinue (Eff.liftEffect (pure 10)))
  check (guardThenContinue (Eff.liftEffect (pure 0)))
  where
  check program = void (Eff.run program (report <<< describe))
