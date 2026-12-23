module Main where

import Prim.Row (class Union)

data Proxy :: Row Type -> Type
data Proxy r = Proxy

emptyRight :: forall t. Union (a :: Int | t) () t => Proxy t -> Int
emptyRight _ = 0

testEmptyRight = emptyRight Proxy

closedRight :: forall r t. Union (a :: Int | r) (b :: Int) t => Proxy r -> Proxy t -> Int
closedRight _ _ = 0

testClosedRight x = closedRight x x

missingLabel :: forall t. Union (a :: Int | t) () (b :: Int | t) => Proxy t -> Int
missingLabel _ = 0

testMissingLabel = missingLabel Proxy

sameLabels :: forall t. Union (a :: Int | t) (b :: Int) (a :: Int, b :: Int | t) => Proxy t -> Int
sameLabels _ = 0

testSameLabels :: Int
testSameLabels = sameLabels (Proxy :: Proxy ())

testSameLabelsOpen = sameLabels Proxy

duplicateLabel :: forall t. Union (a :: Int, a :: Int | t) () (a :: Int | t) => Proxy t -> Int
duplicateLabel _ = 0

testDuplicateLabel = duplicateLabel Proxy

rightLabel :: forall t. Union (a :: Int | t) (b :: Int) (a :: Int | t) => Proxy t -> Int
rightLabel _ = 0

testRightLabel = rightLabel Proxy

class Other (r :: Row Type)

withGiven :: forall t. Other t => Proxy t -> Int
withGiven proxy = missingLabel proxy
