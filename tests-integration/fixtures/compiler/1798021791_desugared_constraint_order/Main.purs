module Main where

import Control.Applicative (pure)
import Control.Apply (class Apply, apply)
import Control.Apply as Apply
import Control.Bind (bind, discard)
import Data.Functor (map)
import Data.Unit (Unit)

class One m where
  one :: m Int

class Tell m where
  tell :: Int -> m Unit

class Mark a where
  mark :: a -> Int

data Three a b c = Three a b c

bindFirst = do
  x <- pure 1
  tell x

discardFirst = do
  tell 1
  one

discardAny first second = do
  first
  second

applyFirst = ado
  x <- one
  tell 1
  in x

pureFirst a = ado
  let x = mark a
  in x

mapFirst a = ado
  let x = mark a
  y <- one
  in y

outermostApplyFirst first second third = ado
  x <- first
  y <- second
  z <- third
  in Three x y z
  where
  apply :: forall f a b. Mark a => Apply f => f (a -> b) -> f a -> f b
  apply = Apply.apply
