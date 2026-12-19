module Main where

import Prelude

import Data.Maybe (Maybe(..))
import Effect (Effect)
import Iris.Effect (None)
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Environment as Environment
import Iris.Effect.Fiber (Exit)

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

run :: Eff None String String -> (Exit String String -> Effect Unit) -> Effect (Eff.Fiber String String)
run = Eff.run Environment.none
