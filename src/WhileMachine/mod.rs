//! WhileMachine是组织一或多个WhileNode的总概念
//! 
//! ## Abstract
//! 
//! WhileMachine是一种对一维线性While块的提供抽象的总概念  
//! 其中While块是一种对内部代码的结构抽象  
//! 在后文中，我们定义While块为WhileNode    
//! 它提供了一套如下结构式编程范式的表达能力  
//! ``` plain
//! while MachineTrigger {
//! 
//!     while NodeTrigger_1 == true {
//!         Closure_1();
//! 
//!         if GlobalSignal == ENDNODE {
//!             NodeTrigger_1 = false;
//!         }
//! 
//!     };
//! 
//!     while NodeTrigger_2 == true {
//!         Closure_2();
//! 
//!         if GlobalSignal == ENDNODE {
//!             NodeTrigger_2 = false;
//!         }
//!     };
//! 
//!     // AndMore
//! 
//!     if GlobalSignal == ENDMACHINE {
//!         MachineTrigger = false
//!     }
//! 
//! }
//! ```
//! 其中，我们所描述的WhileNode即上述伪代码中由NodeTrigger_n所控制的的子While部分  
//! 而WhileMachine即总共的，由MachineTrigger控制的全局While块  
//! 
//! 在整个WhileMachine中，我们假设有一个向所有的WhileNode和WhileMachine共享的信号内存，即“GlobalSignal”  
//! 在While末尾中对GlobalSignal的枚举类型的检测，而决定Node或Machine的开关
//! 
//! 对于GlobalSignal的修改，存在以下两种总可能  
//! - WhileNode内的信号传递,我们尝试在用户闭包内Wrap一个内部变量  
//!   该内部变量使用内部类型的内部方法以修改全局的GlobalSignal  
//! - WhileMachine的控制，现在处于WIP阶段  
//!   我们会考虑统计Machine的“异常”循环次数，并在该变量大于Config定义的次数时自动退出  
//! 
//! 最后，基于WhileMachine的内部实现，它存在我们事先预设的前提  
//! - 单并发流运行，不支持同步。因此它是一个异步模型而不具有并行能力  
//! - 仅考虑支持一维线性的内部WhileNode节点展开  
//!   但你可以考虑在闭包中复用WhileMachine以模拟复杂使用情况  
//! - 不支持各WhileNode间修改全局(WhileMachine域）变量（闭包性质）  
//!   以及各Node间的自闭包域外修改   
//! 
//! ## Detail
//! 
//! #### WhileMachine
//! 
//! WhileMachine是形同如下的内存布局
//! ``` ignore
//! struct WhileMachine {
//!     WhileTable: Vec<WhileNode>,
//!     WhileMachineChannel: WhileMachineChannel,
//! }
//! ``` 
//! 其中，对于WhileTable，我们尝试在下文的WhileNode进行展开表达  
//! 而WhileMachineChannel则对应为GlobalSignal的内容  
//! 
//! 我们期待，对于WhileMachine，在展开方法等效为这样的用户编码模式
//! ``` ignore
//! while MachineTrigger == true {
//! 
//!     while CurrentNodeX.Trigger == true {
//!         (CurrentNodeX.NodeClosures.NodeClosures)();
//!         
//!         match NodeStatus {
//!             OK(UNFINISH) | Err(_) => {
//!                 CurrentNodeX.TurnOn();
//!             }
//!             OK(FINISH) => {
//!                 CurrentNodeX.TurnOff();
//!             }
//!         };
//! 
//!         match MachineStatus {
//!             OK(UNFINISH) | Err(_) => {
//!                 MachineTrigger = false;
//!             }
//!             OK(FINISH) => {
//!                 MachineTrigger = true;
//!             }
//!         };
//! 
//!     };
//! 
//! }
//! ```
//! #### WhileNode
//! 
//! TODO
//! 
//! #### GlobalSignal
//! 
//! TODO
//! 
//! ## Example
//!```
//! use ToyWhile::WhileMachine::WhileBlock::*;
//! 
//! fn main() {
//!     let mut VarY:i32 = 0;
//!     
//!     let mut WhileMachine = WhileMachine::InitWhileMachine();
//! 
//!     let SenderHandle_X = WhileMachine.GetWhileMachineSender();
//!     let Closure_X = move || {
//!         let mut InnerClosure_VarX:i32 = 0;
//! 
//!         println!("HelloWorld,From X");
//!         
//!         while InnerClosure_VarX < 10 {
//!             InnerClosure_VarX += 1;
//!             println!("While Do: InnerClosure_VarX++, Now: {}", InnerClosure_VarX);
//!         }
//! 
//!         SenderHandle_X.Send_AllDone();
//!     };
//! 
//!     WhileMachine.WhileTable.AddSingleWhileNode(true, "Closure_X".to_string(), Closure_X);
//! 
//!     WhileMachine.RunWhileMachine(); 
//! }
//!``` 
//! TODO：ComingSoon

pub mod WhileBlock;
mod Test;
