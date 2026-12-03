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
//! 而WhileMachine即总共的由MachineTrigger控制的全局While块  
//! 
//! 在整个WhileMachine中，我们假设有一个向所有的WhileNode和WhileMachine共享的信号内存，即“GlobalSignal”  
//! 在While末尾中对GlobalSignal的枚举类型的检测，而决定Node或Machine的开关  
//! 
//! 对于GlobalSignal的传递，在内部机制中，我们使用了RustStd所提供的mpsc的Channel  
//! 从而允许将闭包域和WhileMachine内域进行单向的信号传递（而在Channel概念中，这属于消息传递行为范畴以内）  
//! 因此，在WhileMachine中，存在Channel的定义——拥有一个Receiver和作为克隆样本的Sender  
//! 其中，我们为克隆的Sender进行了概念的封装（WhileMachineSender），并在此基础上公开并提供预设的信号传递方法  
//! 
//! WhileMachine的使用可以被概括为这样的流程
//! - 初始化WhileMachine  
//! - 获得Sender封装（WhileMachineSender）  
//! - 定义你的闭包内容，并且确保该闭包  
//!   - 捕获Sender封装，否则你无法向WhileMachine发送信号  
//!     除此之外，请记得补充控制信号发送流程的相关逻辑  
//!   - 闭包属性是FnMut  
//! - 向WhileMachine加入你的闭包  
//! - 调用WhileMachine的方法“RunWhileMachine”  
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
//!     pub WhileTable: WhileTable,
//! 
//!     MachineTrigger: bool,
//!     WhileMachineChannel: WhileMachineChannel,
//! }
//! ``` 
//! 其中，对于WhileTable，它是一个Vec结构的包装  
//! 我们尝试在下文的WhileNode进行展开表达  
//! 而WhileMachineChannel则对应为GlobalSignal的内容  
//! 
//! 我们期待，对于WhileMachine，在展开方法等效为这样的用户编码模式（结构式编程）  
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
//!                 MachineTrigger = true;
//!             }
//!             OK(FINISH) => {
//!                 MachineTrigger = false;
//!             }
//!         };
//! 
//!     };
//! 
//!     //Next:CurrentNodeY, then Z
//!     //And more
//! 
//! }
//! ```
//! 上述代码实际属于类似于Rust的伪代码，仅用作概念展示  
//! 我们对WhileMachine对其抽象为两层  
//! - Machine层，代表结构式编程模式的抽象机器的整个周期  
//! - Node层，代表结构式编程模式中，总层While以下分支的，如同树型结构的子While节点  
//!   其中，我们此处的使用情景被假设为单层，线性展开的简单情况  
//!   如涉及多层，请考虑在Node闭包内继续使用WhileMachine  
//! 其中，上述概念层均处在函数域RunWhileMachine中被体现，在没有调用该函数时，这些概念仅限于内存形式  
//! 
//! RunWhileMachine函数是WhileMachine中的核心函数存在，甚至可以说WhileMachine附属于RunWhileMachine函数  
//! 在预期情况下，它会是一个“意大利面条”式的代码，尽管现在（在该注释写到这里）它仅有70余行  
//! 
//! 在用户完成了在我们的Abstract所描述的操作预备流程，即将调用一次成功的RunWhileMachine函数时  
//! 此时，处于用户的main函数域的主线程（注意：单线程前提）会切换为RunWhileMachine函数域  
//! 其中，此时相关的生命周期长度大小应当遵循如下大小关系：main函数域 > WhileMachine结构 > RunWhileMachine函数域  
//! 
//! 在此之前，如需更为详细的RunWhileMachine内部逻辑细节，请参考源码。在此我们仅提供简单的逻辑描述  
//! 我们定义一个MachineTrigger所控制的While有限自动机，当且仅当Receiver接收到MachineFinish，机器结束运行  
//! 此外，我们假设了用户遗忘了MachineStatus（枚举，包括MachineFinish）的发送，但是所有的Node都已经结束生命（NodeTrigger置False）时的处理  
//! 注意，这并不是一个推荐的结束方式——在WhileMachine的所有Node的Trigger置False时，MachineTrigger也会置False以退出机器  
//! 另请留意：判断MachineFinish信号的match逻辑被写入了for线性循环以内，这一点我们会在后文提及  
//! 
//! 在Machine有限自动机以内，我们定义了一个for循环并以CurrentNode代表WhileTable以内的当前节点，遵守线性顺序  
//! 在选中了CurrentNode时，我们则以此展开CurrentNode内的内存结构，部署Node的子有限自动机  
//! 在上文中，我们提及了这个for循环内包括了MachineStatus的match判断，而不是for以外——这可能产生了不必要的计算  
//! 此处的建议是有效的，前提是我们期待是WhileMachine无法中途退出。而在本文中，此处的期待为否——我们保留了Machine在NodeX的中途结束的可能  
//! 其中，中途退出的逻辑指“当前Node逻辑结束，退出选择CurrentNode的for循环和Machine”，因此在中途退出信号的Node发出者以后，不再运行后续的Node  
//! 
//! 于是，在进入CurrentNode的有限自动机以内，它的行为仅有一个，即运行内部结构的闭包  
//! 运行结束以后，检查Receiver内的Signal，并进行match判断以决定CurrentNode是否退出，选择下一个Node  
//! 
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
