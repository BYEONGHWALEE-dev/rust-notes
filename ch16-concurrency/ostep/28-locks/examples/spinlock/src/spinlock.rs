// OSTEP 28.6 Test And Set / 28.7 Building A Working Spin Lock / 28.9 Compare-And-Swap
// 로드맵 3단계 "직접 만들기": AtomicBool 기반 SpinLock<T>를 std::sync::Mutex<T>와 같은 모양으로.
//
// 설계: 락이 데이터를 소유하고(SpinLock<T>), lock()은 guard를 돌려주며,
//       guard가 Deref/DerefMut로 데이터를 빌려 주고, guard가 drop될 때 unlock한다.
//
// unsafe가 세 군데 나온다(19장 "안전하지 않은 러스트" 미리 보기):
//   1) unsafe impl Sync for SpinLock<T>  — 컴파일러가 스스로 증명할 수 없는 "스레드 간 공유 안전"을 우리가 약속
//   2) &*self.lock.data.get()            — UnsafeCell의 raw pointer를 참조로 바꾸기
//   3) unsafe impl Sync for SpinLockGuard — guard 공유 조건을 바로잡기
use std::cell::UnsafeCell;
use std::hint;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicBool, Ordering};

pub struct SpinLock<T> {
    locked: AtomicBool,
    // UnsafeCell: &self(공유 참조)로부터 &mut T를 꺼낼 수 있는 유일한 합법적 통로(interior mutability의 바닥).
    // RefCell, Mutex, Cell도 모두 안쪽에서 UnsafeCell을 쓴다. 대신 UnsafeCell<T>는 Sync가 아니다.
    data: UnsafeCell<T>,
}

// 왜 필요한가: UnsafeCell<T>가 !Sync라서 SpinLock<T>도 자동으로 !Sync가 된다.
// 그러면 Arc<SpinLock<T>>를 다른 스레드로 보낼 수 없다(Arc<X>: Send 는 X: Send + Sync 필요).
// "locked 플래그로 한 번에 한 스레드만 data에 접근한다"는 것은 우리가 아는 사실이지 컴파일러가 아는 사실이 아니다.
// 그래서 unsafe impl로 약속한다. T: Send 조건: 여러 스레드가 번갈아 T를 &mut로 만지므로
// 사실상 T를 스레드 사이로 "넘기는" 셈이다. std Mutex<T>도 같은 조건(T: Send)이다.
unsafe impl<T: Send> Sync for SpinLock<T> {}

impl<T> SpinLock<T> {
    pub const fn new(data: T) -> Self {
        SpinLock {
            locked: AtomicBool::new(false),
            data: UnsafeCell::new(data),
        }
    }

    pub fn lock(&self) -> SpinLockGuard<'_, T> {
        // compare_exchange(false → true): OSTEP의 CompareAndSwap(flag, 0, 1). 성공해야 진입.
        // Acquire: 락을 얻은 뒤의 읽기/쓰기가 락 획득 "앞"으로 당겨지지 않게 한다.
        while self
            .locked
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            // test-and-test-and-set: 실패했으면 값이 false가 될 때까지 읽기만 하며 기다린다.
            // 매번 쓰기(CAS)를 시도하면 캐시 라인이 코어 사이를 계속 오가서 느리다.
            while self.locked.load(Ordering::Relaxed) {
                hint::spin_loop(); // CPU에 "spin 중"이라고 알림(x86 PAUSE, ARM YIELD/ISB 계열)
            }
        }
        SpinLockGuard { lock: self }
    }

    pub fn try_lock(&self) -> Option<SpinLockGuard<'_, T>> {
        // swap = OSTEP의 TestAndSet: 새 값 true를 쓰고 이전 값을 돌려받는다.
        if self.locked.swap(true, Ordering::Acquire) {
            None // 이전 값이 true → 누가 쥐고 있었다
        } else {
            Some(SpinLockGuard { lock: self })
        }
    }
}

pub struct SpinLockGuard<'a, T> {
    lock: &'a SpinLock<T>,
}

// guard는 &SpinLock<T>만 들고 있어서 자동 판정으로는 "T: Send면 Sync"가 된다.
// 그런데 &guard를 여러 스레드가 공유하면 여러 스레드가 동시에 &T를 얻으므로 T: Sync가 필요하다
// (예: T = Cell<i32>는 Send지만 Sync가 아니다). 명시적 impl이 자동 판정을 대신한다.
unsafe impl<T: Sync> Sync for SpinLockGuard<'_, T> {}

impl<T> Deref for SpinLockGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        // 안전 근거: guard가 존재한다 = 이 스레드가 락을 쥐고 있다 = 다른 &mut T가 없다
        unsafe { &*self.lock.data.get() }
    }
}

impl<T> DerefMut for SpinLockGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // 안전 근거: 락을 쥐었고, &mut self라서 이 guard를 통한 다른 참조도 없다
        unsafe { &mut *self.lock.data.get() }
    }
}

impl<T> Drop for SpinLockGuard<'_, T> {
    fn drop(&mut self) {
        // Release: critical section 안의 쓰기가 unlock "뒤"로 밀리지 않게 한다.
        // 다음에 Acquire로 락을 잡는 스레드는 이 쓰기들을 반드시 본다.
        self.lock.locked.store(false, Ordering::Release);
    }
}
