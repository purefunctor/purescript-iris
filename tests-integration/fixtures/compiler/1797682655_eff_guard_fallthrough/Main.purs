module Main where

import Prelude

import Data.Maybe (Maybe(..))
import Effect (Effect)
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect.Fiber (Exit)

guardThenFail :: Eff () String Int -> Eff () String String
guardThenFail action = do
  value <- action
  case value of
    n | n > 10 -> pure "big"
    _ -> Eff.fail "small"

guardThenJust :: Eff () String (Maybe Int) -> Eff () String String
guardThenJust action = do
  prior <- action
  case prior of
    Just hold | hold == 1 -> pure "same"
    Just _ -> pure "conflict"
    Nothing -> Eff.fail "missing"

run :: Eff () String String -> (Exit String String -> Effect Unit) -> Effect (Eff.Fiber String String)
run = Eff.run {}
