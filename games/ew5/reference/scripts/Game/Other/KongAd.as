package Game.Other
{
   import flash.display.Loader;
   import flash.display.Sprite;
   import flash.events.Event;
   import flash.events.MouseEvent;
   import flash.net.URLRequest;
   import flash.net.navigateToURL;
   
   public class KongAd extends Sprite
   {
      
      private var url1:String = "http://www.kongnet.net/www/delivery/avw.php?zoneid=13&cb=12349081234&n=a9146632";
      
      private var url2:String = "http://www.kongnet.net/www/delivery/ck.php?n=a9146632&cb=21349871";
      
      private var loader:Loader;
      
      public function KongAd()
      {
         super();
         var _loc1_:URLRequest = new URLRequest(this.url1);
         this.loader = new Loader();
         this.loader.load(_loc1_);
         addChild(this.loader);
         this.loader.addEventListener(MouseEvent.CLICK,this.onClick);
         this.buttonMode = true;
      }
      
      public function onCompleted(param1:Event) : void
      {
         trace("LOADER COMPLETED");
      }
      
      public function onClick(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest(this.url2);
         navigateToURL(_loc2_,"_blank");
         trace("CLICKED");
      }
   }
}

