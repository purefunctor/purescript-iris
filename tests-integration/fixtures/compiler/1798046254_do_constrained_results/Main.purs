module Main where

class Offset where
  offset :: Int

instance Offset where
  offset = 10

data Box a = Box Int a

bind :: forall a b. Box a -> (a -> Box b) -> Offset => Box b
bind (Box _ value) next = case next value of
  Box _ result -> Box offset result

discard :: forall a b. Box a -> (a -> Box b) -> Offset => Box b
discard = bind

bound :: Box Int
bound = do
  _ <- Box 0 1
  second <- Box 0 2
  Box 0 second

discarded :: Box Int
discarded = do
  Box 0 1
  Box 0 2
  Box 0 3
