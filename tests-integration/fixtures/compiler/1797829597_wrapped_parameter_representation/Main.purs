module Main where

newtype Age = Age Int
newtype Tagged tag a = Tagged a
type Labelled tag = Tagged tag
type Years = Labelled String Age

twice :: (Years -> Years) -> Years -> Array Years
twice next years =
  let result = next years
  in [result, result]
