use std::error::Error;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::{env, str, thread};


fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    let addr = &args[1];
    echo_server(addr)?;
    Ok(())
}


fn echo_server(address: &str) -> Result<(), Box<dyn Error>> {
    // [1] 指定されたアドレスでソケットを作成して待ち受け開始。
    //     まだ通信は発生しておらず、カーネルに「このポートで接続を待つ」と登録している状態。
    let listener = TcpListener::bind(address)?;

    loop {
        // [2] クライアントからの接続要求を受け入れる。
        //     TCPの3ウェイハンドシェイクが完了するまでブロックし、
        //     接続済みの通信ソケット（TcpStream）と相手のアドレスを返す。
        let (mut stream, _) = listener.accept()?; 

        // [3] 新しいスレッドを作って、このクライアント専用の通信処理を担当させる。
        //     move によって stream の所有権を新しいスレッドへ移動する。
        thread::spawn(move || {               
            let mut buffer = [0u8; 1024]; // 受信データを書き込むための1KBバッファを確保

            loop {
                // [4] クライアントからデータを受信する。
                //     stream（通信ソケット）から最大1024バイト読み取り、buffer の中身を上書きする。
                //     データが届くまでブロックし、実際に読み取ったバイト数を nbytes に返す。
                let nbytes = stream.read(&mut buffer).unwrap(); 

                // [6] 読み取ったバイト数が 0 の場合は、クライアントが接続を閉じたことを意味する。
                //     これ以上やり取りできないので、このスレッドの処理を終了する。
                if nbytes == 0 {                             
                    return;
                }

                // クライアントから受信したデータを UTF-8 文字列として標準出力に表示する。
                print!("{}", str::from_utf8(&buffer[..nbytes]).unwrap());

                // [5] 受け取ったデータをそのまま送り返す（エコー）。
                //     buffer の先頭 nbytes 分をクライアントへ書き込み、送信完了するまでブロックする。
                stream.write_all(&buffer[..nbytes]).unwrap(); 
            }
        });
    }
}