module Main where

import Hidden (needAge)

class Scope a

inferred = { first, second }
  where
  first :: forall a. Scope a => a -> Int
  first _ = needAge

  second :: forall a. Scope a => a -> Int
  second _ = needAge

checked :: Int
checked = 0
  where
  first :: forall a. Scope a => a -> Int
  first _ = needAge

  second :: forall a. Scope a => a -> Int
  second _ = needAge

class Members a where
  first :: forall b. Scope b => a -> b -> Int
  second :: forall b. Scope b => a -> b -> Int

instance Members Int where
  first _ _ = needAge
  second _ _ = needAge
