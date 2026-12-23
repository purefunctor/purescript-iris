module Main where

import Prim.TypeError (class Fail, Text)

class First a where
  first :: a -> Int

class Second a where
  second :: a -> Int

class Third a where
  third :: a -> Int

class Both t u v w | t -> u v w

class Trigger t u v w where
  trigger :: t -> u -> v -> w -> Int

data Box = Box

data Tag = Tag

instance Fail (Text "first") => First Box where
  first _ = 0

instance Fail (Text "second") => Second Box where
  second _ = 0

instance Fail (Text "third") => Third Box where
  third _ = 0

instance Both Tag Box Box Box

instance Both t u v w => Trigger t u v w where
  trigger _ _ _ _ = 0

join :: Int -> Int -> Int
join left _ = left

before u v w = join (join (first u) (join (second v) (third w))) (trigger Tag u v w)

after u v w = join (join (first u) (join (second v) (third w))) (trigger Tag u v w)

helper2 :: forall w v u t. Trigger t u v w => t -> u -> v -> w -> Int
helper2 = trigger

use2 u v w = join (join (first u) (join (second v) (third w))) (helper2 Tag u v w)
