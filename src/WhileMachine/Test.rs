use std::cell::RefCell;
use std::rc::Rc;

use crate::WhileMachine::Machine::*;

#[test]
//如果测试通过，该函数
//- cargo test -- --nocapture ；会提示“HelloWorld,From ?”，存在3个提示
//- cargo test ；passed数字+1
fn Test_RunWhileMachine() {
    let mut WhileMachine = WhileMachine::InitWhileMachine();

    //简单测试是否能够运行
    let SenderHandle_X = WhileMachine.GetWhileMachineSender();
    let SenderHandle_Y = WhileMachine.GetWhileMachineSender();
    let SenderHandle_Z = WhileMachine.GetWhileMachineSender();
    let Closure_X = move || {
        println!("HelloWorld,From X");

        SenderHandle_X.Send_NodeDone();
    };
    
    let Closure_Y = move || {
        println!("HelloWorld,From Y");

        SenderHandle_Y.Send_NodeDone();
    };

    let Closure_Z = move || {
        println!("HelloWorld,From Z");

        SenderHandle_Z.Send_AllDone();
    };

    WhileMachine.WhileTable.AddSingleWhileNode(true, "Closure_X".to_string(), Closure_X);
    WhileMachine.WhileTable.AddSingleWhileNode(true, "Closure_Y".to_string(), Closure_Y);
    WhileMachine.WhileTable.AddSingleWhileNode(true, "Closure_Z".to_string(), Closure_Z);

    
    WhileMachine.RunWhileMachine(); 
}

#[test]
//如果测试通过，该函数
//- cargo test -- --nocapture ；会提示“HelloWorld,From ?”
//  在此之后，对于
//  - X，进行一次while循环并在循环一次之后提示“Report”。在闭包内封闭
//  - Y，进行一次变量分歧，最初分歧不可能实现；但在每一次RunWhileMachine时逐渐满足AllDone条件
//  - Z，无改动
//- cargo test ；passed数字+1
fn Test_RunWhileMachine_Complex() {
    let mut WhileMachine = WhileMachine::InitWhileMachine();

    let SenderHandle_X = WhileMachine.GetWhileMachineSender();
    let SenderHandle_Y = WhileMachine.GetWhileMachineSender();
    let SenderHandle_Z = WhileMachine.GetWhileMachineSender();
    
    //内部逻辑复杂的使用
    let Closure_X = move || {
        let mut VarX:i32 = 0;
        println!("HelloWorld,From X");

        //加入一个while循环
        while VarX <= 10 {
            println!("X's Report: VarX = {}", VarX);
            VarX += 1;
        }
        
        SenderHandle_X.Send_NodeDone();
    };
    
    //闭包内变量会随着调用而结束自己的生命周期
    //如果你需要持久化保存，你可能需要在用户域内提供对应内存
    //这是一个缺陷——你甚至需要考虑某些类型是否实现了Copy
    //这样会导致你的所有者在传入闭包时，仅拷贝值再创造一个新所有者
    //此处的问题是它不是共享内存，尽管共享内存是有风险的
    let VarY = Rc::new(RefCell::new(0_i32 ) );
    let Var_Y_Handle = Rc::clone(&VarY);
    

    //涉及闭包域外逻辑的使用
    let Closure_Y = move || {

        //VarY不能在闭包内保持内存状态
        //后果：会导致WhileMachine在Run时，闭包内VarY在每次Run的循环中被反复初始化
        //解决：令VarY处于比WhileMachine生命周期更长的函数域，即用户域
        //  - 函数域生命周期：用户域（main）>WhileMachine域（内部方法）>闭包域（内部方法的闭包调用）
        //  - 缺陷：变量不能隔离在Closure内，很可能导致用户域的变量名混乱，不适宜大规模代码投入
        //    或者说，闭包内变量声明在WhileMachine设计意图中属于冗余部分，所以我们不认为它要被解决

        //let mut VarY:i32 = 0;

        println!("HelloWorld,From Y");

        if *Var_Y_Handle.borrow_mut() < 10 {
            println!("Y's Report: VarY != 10(Now:{}), NodeY Not Done Here", *Var_Y_Handle.borrow_mut());
            *Var_Y_Handle.borrow_mut() += 1;
            SenderHandle_Y.Send_NotDone();
        } else {
            println!("Y's Report: VarY = 10(Now:{}), Well Done", *Var_Y_Handle.borrow_mut());
            SenderHandle_Y.Send_NodeDone();
        }
        
    };

    let Closure_Z = move || {
        println!("HelloWorld,From Z");

        SenderHandle_Z.Send_AllDone();
    };

    WhileMachine.WhileTable.AddSingleWhileNode(true, "Closure_X".to_string(), Closure_X);
    WhileMachine.WhileTable.AddSingleWhileNode(true, "Closure_Y".to_string(), Closure_Y);
    WhileMachine.WhileTable.AddSingleWhileNode(true, "Closure_Z".to_string(), Closure_Z);


    WhileMachine.RunWhileMachine(); 

    println!("VarY = {}", VarY.borrow())
}

#[test]
//CPE: Cross-Programs Execution
fn Test_RunWhileMachine_CPE() {
    let mut WhileMachine = WhileMachine::InitWhileMachine();

    let SenderHandle_X = WhileMachine.GetWhileMachineSender();
    let SenderHandle_Y = WhileMachine.GetWhileMachineSender();

    let FunctionName_X: String = "Closure_X".to_string();
    let FunctionName_Y: String = "Closure_Y".to_string();

    //类型i32因为实现了Copy，Rust闭包会直接创建新所有者并值移动
    //这会导致Var_X/Var_Y会在闭包内新建新的隐形所有者，无法修改用户域的
    let Var_X = Rc::new(RefCell::new(0_i32 ) );
    let Var_Y = Rc::new(RefCell::new(0_i32 ) );
    let Var_X_Handle = Rc::clone(&Var_X);
    let Var_X_Handle_ForY = Rc::clone(&Var_X);
    let Var_Y_Handle = Rc::clone(&Var_Y);
    let Var_Y_Handle_ForX = Rc::clone(&Var_Y);

    let Closure_X = move || {
        *Var_Y_Handle.borrow_mut() += 1;

        println!("VarY += 1({}), X Report", *Var_Y_Handle.borrow());
        //println!("{}", Var_X);

        // (14 / 2) = 7
        if *Var_X_Handle_ForY.borrow() >= 14 {
            //Closure_X Lose

            println!("Closure_X Win!");

            //NEVER
            SenderHandle_X.Send_AllDone();
        } else {
            SenderHandle_X.Send_ResetNode("Closure_Y".to_string());
        }
    };
    let Closure_Y = move || {
        *Var_X_Handle.borrow_mut() += 2;

        println!("VarX += 2({}), Y Report", *Var_X_Handle.borrow());
        //println!("{}", Var_Y);

        // (3 / 1) = 3
        if *Var_Y_Handle_ForX.borrow() >= 3 {
            //Closure_Y Win

            println!("Closure_Y Win!");

            SenderHandle_Y.Send_AllDone();
        } else {
            SenderHandle_Y.Send_ResetNode("Closure_X".to_string());
        }
    };

    WhileMachine.WhileTable.AddSingleWhileNode(true, FunctionName_X, Closure_X);
    WhileMachine.WhileTable.AddSingleWhileNode(true, FunctionName_Y, Closure_Y);

    WhileMachine.RunWhileMachine();

    println!("Var_X = {}, it need to 14. So it is lose", Var_X.borrow() );
    println!("Var_Y = {}, it need to 3. So it is win", Var_Y.borrow() );

}

#[test]
fn Test_RunWhileMachine_InnerClosureWhileMachine() {
    let mut WhileMachine = WhileMachine::InitWhileMachine();

    let SenderHandle = WhileMachine.GetWhileMachineSender();

    let Closure = move || {
        let mut NodeWhileMachine = WhileMachine::InitWhileMachine();

        let NodeSenderHandle = NodeWhileMachine.GetWhileMachineSender();

        let NodeClosure = move || {
            println!("HelloWorld, From InnerClosure");

            NodeSenderHandle.Send_AllDone();
        };

        NodeWhileMachine.WhileTable.AddSingleWhileNode(true, "Closure".to_string(), NodeClosure);

        NodeWhileMachine.RunWhileMachine();

        println!("HelloWorld, InnerClosure is Done");
        SenderHandle.Send_AllDone();
    };

    WhileMachine.WhileTable.AddSingleWhileNode(true, "Closure".to_string(), Closure);

    WhileMachine.RunWhileMachine();
}