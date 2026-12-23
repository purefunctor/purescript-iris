module Hidden (Age, makeAge) where

newtype Age = Age Int

makeAge :: Int -> Age
makeAge = Age
