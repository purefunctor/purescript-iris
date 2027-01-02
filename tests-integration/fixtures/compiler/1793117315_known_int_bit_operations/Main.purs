module Main where

import Data.Int.Bits (complement, shl, shr, zshr, (.&.), (.^.), (.|.))

bitAnd :: Int -> Int -> Int
bitAnd left right = left .&. right

bitOr :: Int -> Int -> Int
bitOr left right = left .|. right

bitXor :: Int -> Int -> Int
bitXor left right = left .^. right

shiftLeft :: Int -> Int -> Int
shiftLeft value count = shl value count

shiftRight :: Int -> Int -> Int
shiftRight value count = shr value count

zeroFillShiftRight :: Int -> Int -> Int
zeroFillShiftRight value count = zshr value count

bitComplement :: Int -> Int
bitComplement value = complement value

lowByte :: Int -> Int
lowByte value = (value .&. 255) .|. (complement 0 .&. 0)

partiallyAppliedAnd :: Int -> Int
partiallyAppliedAnd = (.&.) 15

bitLiterals :: Array Int
bitLiterals = [ 11 .&. 6, 11 .|. 6, 11 .^. 6 ]

shiftLiterals :: Array Int
shiftLiterals = [ shl 1 (complement 0), shr (complement 6) 33, zshr (complement 0) 32, zshr (complement 0) 1 ]

successiveShifts :: Int -> Int
successiveShifts value = shl (shl value 2) 3
