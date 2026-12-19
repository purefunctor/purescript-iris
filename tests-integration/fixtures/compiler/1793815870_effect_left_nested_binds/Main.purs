module Main (run) where

import Prelude

import Data.Array as Array
import Effect (Effect)
import Effect.Ref as Ref
import Iris.Effect.Eff (Eff)
import Iris.Effect.Eff as Eff
import Iris.Effect (None)
import Iris.Effect.Environment as Environment

counted :: Eff None String Int
counted =
  Array.foldl (\action _ -> action >>= \value -> pure (value + 1)) (pure 0) (Array.range 1 100000)

sequenced :: Ref.Ref Int -> Eff None String Int
sequenced effects =
  Array.foldl (\action _ -> action *> Eff.liftEffect (Ref.modify (_ + 1) effects)) (pure 0)
    (Array.range 1 100000)

mapped :: Eff None String Int
mapped = Array.foldl (\action _ -> map (_ + 1) action) (pure 0) (Array.range 1 100000)

applied :: Eff None String Int
applied = Array.foldl (\action _ -> (+) <$> action <*> pure 1) (pure 0) (Array.range 1 100000)

run :: (String -> Effect Unit) -> Effect Unit
run report = void do
  Eff.launch { onUncaught: \failure -> report ("uncaught " <> failure) } Environment.none do
    total <- counted
    Eff.liftEffect (report ("total " <> show total))
    effects <- Eff.liftEffect (Ref.new 0)
    last <- sequenced effects
    performed <- Eff.liftEffect (Ref.read effects)
    Eff.liftEffect (report ("effects " <> show last <> " " <> show performed))
    mappedTotal <- mapped
    Eff.liftEffect (report ("mapped " <> show mappedTotal))
    appliedTotal <- applied
    Eff.liftEffect (report ("applied " <> show appliedTotal))
