module Main where

import Prelude

type Step = Int -> Int

increment :: Step
increment n = n + 1

ignore :: (forall a. Show a => a -> Step) -> Step
ignore _ = increment

class Walk a where
  walk :: a -> Step

data Item = Item

instance Walk Item where
  walk = const (ignore (const (const (walk Item) (const increment))))

walked :: Int
walked = walk Item 1
